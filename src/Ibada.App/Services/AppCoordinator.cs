using System.Diagnostics;
using System.IO;
using System.Net.Http;
using System.Windows;
using System.Windows.Threading;
using Ibada.App.Native;
using Ibada.Core.Calculation;
using Ibada.Core.Models;
using Ibada.Core.Services;
using Ibada.Core.Storage;
using Microsoft.Win32;

namespace Ibada.App.Services;

public sealed class AppCoordinator : IDisposable
{
    public HttpClient Http { get; }
    public SettingsStore SettingsStore { get; }
    public AppSettings Settings { get; private set; }
    public PrayerScheduleService ScheduleService { get; }
    public LockScreenWidgetService LockScreenService { get; }
    public AdhanAlertService AlertService { get; }
    public TrayIconService TrayService { get; }

    public DailyPrayerSchedule TodaySchedule { get; private set; }
    public DailyPrayerSchedule TomorrowSchedule { get; private set; }
    public PrayerCountdownSnapshot Snapshot { get; private set; }
    public QiblaInfo Qibla { get; private set; }

    public bool IsInteractiveSurfaceVisible { get; private set; }
    public string ActiveTimerModeLabel { get; private set; } = "60s Eco-Sleep";

    public event Action? StateUpdated;
    public event Action? ThemeOrLanguageChanged;
    public event Action<string, string, bool>? AdhanBannerTriggered;

    private readonly DispatcherTimer _ecoTimer;
    private bool _sessionLocked;
    private DateOnly _loadedDate;
    private PrayerKind? _lastRenderedLockScreenNextPrayer;
    private string? _lastFiredAlertKey;
    private string? _lastFiredPreReminderKey;

    public AppCoordinator()
    {
        Http = new HttpClient
        {
            Timeout = TimeSpan.FromSeconds(8)
        };
        Http.DefaultRequestHeaders.UserAgent.ParseAdd("3ibada/1.0 (Windows 11; Native)");

        SettingsStore = new SettingsStore();
        Settings = SettingsStore.Load();

        ScheduleService = new PrayerScheduleService(Http, Path.Combine(SettingsStore.SettingsDirectory, "cache"));
        LockScreenService = new LockScreenWidgetService(SettingsStore.SettingsDirectory);
        AlertService = new AdhanAlertService();
        TrayService = new TrayIconService();

        // Instant synchronous offline seed before async official API resolves (<1ms startup!)
        var now = GetLocationNow();
        _loadedDate = DateOnly.FromDateTime(now);
        TodaySchedule = AstronomicalPrayerCalculator.CalculateDay(_loadedDate, Settings.Location);
        TomorrowSchedule = AstronomicalPrayerCalculator.CalculateDay(_loadedDate.AddDays(1), Settings.Location);
        Snapshot = PrayerCountdownEngine.Evaluate(now, TodaySchedule, TomorrowSchedule);
        Qibla = QiblaCalculator.Compute(Settings.Location.Latitude, Settings.Location.Longitude);

        _ecoTimer = new DispatcherTimer(DispatcherPriority.Background);
        _ecoTimer.Tick += OnEcoTimerTick;

        SystemEvents.PowerModeChanged += OnPowerModeChanged;
        SystemEvents.SessionSwitch += OnSessionSwitch;

        UpdateEcoTimerCadence();
    }

    public async Task InitializeAsync()
    {
        await RefreshSchedulesAsync();
        if (Settings.LockScreenWidgetEnabled)
        {
            await SyncLockScreenIfNeededAsync(force: true);
        }
        Win32TaskbarInterop.TrimBackgroundWorkingSet();
        StateUpdated?.Invoke();
    }

    public DateTime GetLocationNow()
    {
        var today = DateOnly.FromDateTime(DateTime.UtcNow);
        double offsetHours = Settings.Location.ResolveUtcOffsetHours(today);
        return DateTime.UtcNow.AddHours(offsetHours);
    }

    public void SetInteractiveSurfaceVisible(bool visible)
    {
        if (IsInteractiveSurfaceVisible == visible) return;
        IsInteractiveSurfaceVisible = visible;
        UpdateEcoTimerCadence();
        if (!visible)
        {
            Win32TaskbarInterop.TrimBackgroundWorkingSet();
        }
    }

    public async Task UpdateLocationAsync(LocationProfile newLocation)
    {
        Settings.Location = newLocation;
        SettingsStore.Save(Settings);
        Qibla = QiblaCalculator.Compute(newLocation.Latitude, newLocation.Longitude);
        await RefreshSchedulesAsync();
        await SyncLockScreenIfNeededAsync(force: Settings.LockScreenWidgetEnabled);
    }

    public void SaveSettings(bool notifyThemeOrLang = false)
    {
        SettingsStore.Save(Settings);
        if (notifyThemeOrLang)
            ThemeOrLanguageChanged?.Invoke();
        RecalculateTick();
    }

    public async Task RefreshSchedulesAsync()
    {
        var now = GetLocationNow();
        _loadedDate = DateOnly.FromDateTime(now);
        var (today, tomorrow) = await ScheduleService.GetTodayAndTomorrowAsync(Settings.Location, now);
        TodaySchedule = today;
        TomorrowSchedule = tomorrow;
        RecalculateTick();
    }

    public async Task<(bool Applied, string OutputPath, string Message)> ForceSyncLockScreenAsync()
    {
        var res = await LockScreenService.UpdateLockScreenAsync(
            TodaySchedule,
            Snapshot,
            Settings.Location,
            Settings.LockScreenPlacement,
            Settings.Language);
        _lastRenderedLockScreenNextPrayer = Snapshot.NextPrayer;
        return res;
    }

    public double GetWorkingSetMegabytes()
    {
        using var proc = Process.GetCurrentProcess();
        return Math.Round(proc.WorkingSet64 / (1024.0 * 1024.0), 1);
    }

    private void OnEcoTimerTick(object? sender, EventArgs e)
    {
        if (_sessionLocked) return;
        RecalculateTick();
        UpdateEcoTimerCadence();
    }

    private void RecalculateTick()
    {
        var now = GetLocationNow();
        var currentDay = DateOnly.FromDateTime(now);

        if (currentDay != _loadedDate)
        {
            _loadedDate = currentDay;
            _ = RefreshSchedulesAsync();
            return;
        }

        Snapshot = PrayerCountdownEngine.Evaluate(now, TodaySchedule, TomorrowSchedule);

        string nextName = LocalizationService.PrayerName(Snapshot.NextPrayer, Settings.Language);
        string remShort = PrayerCountdownEngine.FormatCountdown(Snapshot.Remaining, includeSeconds: false);
        TrayService.UpdateTooltip($"3ibada · {Settings.Location.CityName}\n{nextName} ({Snapshot.NextPrayerTime:HH:mm}) {remShort}");

        CheckAlerts(now);

        if (Settings.LockScreenWidgetEnabled && _lastRenderedLockScreenNextPrayer != Snapshot.NextPrayer)
        {
            _ = SyncLockScreenIfNeededAsync(force: true);
        }

        StateUpdated?.Invoke();
    }

    private void CheckAlerts(DateTime now)
    {
        PrayerKind[] obligatory = [PrayerKind.Fajr, PrayerKind.Dhuhr, PrayerKind.Asr, PrayerKind.Maghrib, PrayerKind.Isha];
        foreach (var kind in obligatory)
        {
            if (Settings.EnabledAlerts.TryGetValue(kind, out bool enabled) && !enabled)
                continue;

            var pTime = TodaySchedule.GetTime(kind);
            var pDateTime = TodaySchedule.Date.ToDateTime(pTime);
            double diffSec = (pDateTime - now).TotalSeconds;

            // Pre-prayer reminder check
            if (Settings.PrePrayerReminderMinutes > 0)
            {
                double preTargetSec = Settings.PrePrayerReminderMinutes * 60.0;
                string preKey = $"{TodaySchedule.Date:yyyyMMdd}_{kind}_pre";
                if (diffSec <= preTargetSec && diffSec > preTargetSec - 55 && _lastFiredPreReminderKey != preKey)
                {
                    _lastFiredPreReminderKey = preKey;
                    string pName = LocalizationService.PrayerName(kind, Settings.Language);
                    string title = $"۞ {pName} in {Settings.PrePrayerReminderMinutes} min";
                    string body = $"{Settings.Location.CityName} · Adhan at {pTime:HH:mm}";
                    TrayService.ShowPrayerNotification(title, body);
                    AdhanBannerTriggered?.Invoke(title, body, false);
                }
            }

            // Exact Adhan time check (within 55s window after prayer entry)
            string alertKey = $"{TodaySchedule.Date:yyyyMMdd}_{kind}_adhan";
            if (diffSec <= 2 && diffSec >= -55 && _lastFiredAlertKey != alertKey)
            {
                _lastFiredAlertKey = alertKey;
                string pName = LocalizationService.PrayerName(kind, Settings.Language);
                string title = $"۞ Hayya 'ala-s-Salah · {pName} ({pTime:HH:mm})";
                string body = $"حي على الصلاة · {Settings.Location.CityName}";
                AlertService.PlayAlertSound(Settings.SoundMode, Settings.CustomAdhanFilePath);
                TrayService.ShowPrayerNotification(title, body);
                AdhanBannerTriggered?.Invoke(title, body, true);
            }
        }
    }

    private async Task SyncLockScreenIfNeededAsync(bool force)
    {
        if (!force && !Settings.LockScreenWidgetEnabled)
            return;

        _lastRenderedLockScreenNextPrayer = Snapshot.NextPrayer;
        await LockScreenService.UpdateLockScreenAsync(
            TodaySchedule,
            Snapshot,
            Settings.Location,
            Settings.LockScreenPlacement,
            Settings.Language);
    }

    private void UpdateEcoTimerCadence()
    {
        _ecoTimer.Stop();
        if (_sessionLocked)
        {
            ActiveTimerModeLabel = "Suspended (Locked)";
            return;
        }

        bool needSecondPrecision = IsInteractiveSurfaceVisible || Snapshot.Remaining.TotalSeconds <= 90;
        if (needSecondPrecision)
        {
            _ecoTimer.Interval = TimeSpan.FromSeconds(1);
            ActiveTimerModeLabel = "1s Live Studio";
        }
        else
        {
            // Sleep until the exact start of the next wall-clock minute -> 0.00% idle CPU!
            int secIntoMinute = DateTime.Now.Second;
            int waitSec = Math.Clamp(60 - secIntoMinute, 5, 60);
            _ecoTimer.Interval = TimeSpan.FromSeconds(waitSec);
            ActiveTimerModeLabel = "60s Zero-Battery Eco";
        }

        _ecoTimer.Start();
    }

    private void OnPowerModeChanged(object sender, PowerModeChangedEventArgs e)
    {
        if (e.Mode == PowerModes.Suspend)
        {
            _sessionLocked = true;
            _ecoTimer.Stop();
        }
        else if (e.Mode == PowerModes.Resume)
        {
            _sessionLocked = false;
            Application.Current?.Dispatcher.BeginInvoke(() =>
            {
                RecalculateTick();
                UpdateEcoTimerCadence();
            });
        }
    }

    private void OnSessionSwitch(object sender, SessionSwitchEventArgs e)
    {
        if (e.Reason == SessionSwitchReason.SessionLock)
        {
            _sessionLocked = true;
            _ecoTimer.Stop();
        }
        else if (e.Reason == SessionSwitchReason.SessionUnlock)
        {
            _sessionLocked = false;
            Application.Current?.Dispatcher.BeginInvoke(() =>
            {
                RecalculateTick();
                UpdateEcoTimerCadence();
            });
        }
    }

    public void Dispose()
    {
        _ecoTimer.Stop();
        SystemEvents.PowerModeChanged -= OnPowerModeChanged;
        SystemEvents.SessionSwitch -= OnSessionSwitch;
        AlertService.StopSound();
        TrayService.Dispose();
        Http.Dispose();
    }
}
