using System.IO;
using System.Threading;
using System.Windows;
using System.Windows.Media;
using System.Windows.Media.Imaging;
using Ibada.App.Native;
using Ibada.App.Services;
using Ibada.App.Windows;
using Ibada.Core.Models;

namespace Ibada.App;

public partial class App : Application
{
    private const string MutexName = @"Local\IbadaSalatCompanionSingleton_v2";
    private const string ActivateEventName = @"Local\IbadaSalatActivateStudio_v2";

    private Mutex? _singleInstanceMutex;
    private EventWaitHandle? _activateEvent;
    private CancellationTokenSource? _ipcCts;

    private AppCoordinator? _coordinator;
    private TaskbarWidgetWindow? _taskbarWidget;
    private TaskbarFlyoutWindow? _flyoutWindow;
    private DesktopWidgetWindow? _desktopWidget;
    private MainWindow? _studioWindow;
    private bool _creatingTaskbarWidget;

    protected override async void OnStartup(StartupEventArgs e)
    {
        base.OnStartup(e);

        DispatcherUnhandledException += (_, args) =>
        {
            try
            {
                var logDir = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "3ibada");
                Directory.CreateDirectory(logDir);
                File.AppendAllText(Path.Combine(logDir, "error.log"), $"[{DateTime.Now:O}] {args.Exception}\n\n");
            }
            catch { }
        };

        int capIdx = Array.FindIndex(e.Args, a => string.Equals(a, "--capture-verification", StringComparison.OrdinalIgnoreCase));
        bool isVerificationRun = capIdx >= 0 && capIdx + 1 < e.Args.Length;

        if (!isVerificationRun)
        {
            _singleInstanceMutex = new Mutex(true, MutexName, out bool createdNew);
            if (!createdNew)
            {
                try
                {
                    using var existing = EventWaitHandle.OpenExisting(ActivateEventName);
                    existing.Set();
                }
                catch { }
                Shutdown(0);
                return;
            }

            _activateEvent = new EventWaitHandle(false, EventResetMode.AutoReset, ActivateEventName);
            _ipcCts = new CancellationTokenSource();
            StartSingleInstanceListener(_activateEvent, _ipcCts.Token);
        }

        _coordinator = new AppCoordinator();
        ThemePaletteManager.ApplyTheme(_coordinator.Settings.Theme);

        _coordinator.TrayService.OpenStudioRequested += ShowStudioWindow;
        _coordinator.TrayService.ToggleTaskbarWidgetRequested += ToggleTaskbarWidget;
        _coordinator.TrayService.ToggleDesktopWidgetRequested += ToggleDesktopWidget;
        _coordinator.TrayService.SyncLockScreenRequested += async () => await _coordinator.ForceSyncLockScreenAsync();
        _coordinator.TrayService.ExitRequested += PerformCleanExit;

        _coordinator.AdhanBannerTriggered += (title, body, _) =>
        {
            Dispatcher.BeginInvoke(() => new AdhanBannerWindow(_coordinator, title, body).Show());
        };

        _flyoutWindow = new TaskbarFlyoutWindow(_coordinator);
        _flyoutWindow.OpenStudioRequested += ShowStudioWindow;

        _desktopWidget = new DesktopWidgetWindow(_coordinator);
        _desktopWidget.OpenStudioRequested += ShowStudioWindow;
        if (_coordinator.Settings.DesktopWidgetEnabled)
            _desktopWidget.Show();

        bool startInBackground = e.Args.Any(a =>
            string.Equals(a, "--background", StringComparison.OrdinalIgnoreCase) ||
            string.Equals(a, "--minimized", StringComparison.OrdinalIgnoreCase));

        if (!startInBackground)
            ShowStudioWindow();

        if (_coordinator.Settings.TaskbarWidgetEnabled)
            await EnsureTaskbarWidgetAsync();

        await _coordinator.InitializeAsync();

        if (isVerificationRun)
        {
            await CaptureAllSurfacesForVerificationAsync(e.Args[capIdx + 1]);
            PerformCleanExit();
        }
    }

    private async Task EnsureTaskbarWidgetAsync()
    {
        if (_coordinator is null || _creatingTaskbarWidget) return;

        if (_taskbarWidget is not null)
        {
            await _taskbarWidget.AttachAndShowAsync();
            _taskbarWidget.RefreshDisplay();
            return;
        }

        _creatingTaskbarWidget = true;
        try
        {
            var widget = new TaskbarWidgetWindow(_coordinator);
            widget.OpenStudioRequested += ShowStudioWindow;
            widget.FlyoutToggleRequested += bounds =>
            {
                if (_flyoutWindow is null) return;
                if (_flyoutWindow.IsVisible) _flyoutWindow.HideFlyout();
                else _flyoutWindow.ShowAbovePill(bounds);
            };

            // Explorer restart, monitor change or DPI change destroys the hosted window: rebuild it.
            widget.RecreationRequired += async () =>
            {
                var old = _taskbarWidget;
                _taskbarWidget = null;
                try { old?.Close(); } catch { }
                await Task.Delay(1000);
                if (_coordinator?.Settings.TaskbarWidgetEnabled == true)
                    await EnsureTaskbarWidgetAsync();
            };

            _taskbarWidget = widget;
            await widget.AttachAndShowAsync();
        }
        catch (Exception ex)
        {
            _taskbarWidget = null;
            try
            {
                var logDir = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "3ibada");
                Directory.CreateDirectory(logDir);
                File.AppendAllText(Path.Combine(logDir, "error.log"), $"[{DateTime.Now:O}] taskbar attach failed: {ex}\n\n");
            }
            catch { }
        }
        finally
        {
            _creatingTaskbarWidget = false;
        }
    }

    private void StartSingleInstanceListener(EventWaitHandle handle, CancellationToken token)
    {
        Task.Run(() =>
        {
            var handles = new WaitHandle[] { handle, token.WaitHandle };
            while (!token.IsCancellationRequested)
            {
                if (WaitHandle.WaitAny(handles) == 0)
                    Dispatcher.BeginInvoke(ShowStudioWindow);
                else
                    break;
            }
        }, token);
    }

    public void ShowStudioWindow()
    {
        if (_coordinator is null) return;

        if (_studioWindow is null)
        {
            _studioWindow = new MainWindow(
                _coordinator,
                onTaskbarVisibilityChanged: SyncTaskbarWidgetVisibility,
                onDesktopVisibilityChanged: SyncDesktopWidgetVisibility,
                onFullExitRequested: PerformCleanExit);
            MainWindow = _studioWindow;
        }

        if (!_studioWindow.IsVisible)
            _studioWindow.Show();

        if (_studioWindow.WindowState == WindowState.Minimized)
            _studioWindow.WindowState = WindowState.Normal;

        _studioWindow.Topmost = true;
        _studioWindow.Activate();
        _studioWindow.Topmost = false;
        _studioWindow.Focus();

        _coordinator.SetInteractiveSurfaceVisible(true);
    }

    private async Task CaptureAllSurfacesForVerificationAsync(string outDir)
    {
        Directory.CreateDirectory(outDir);
        if (_coordinator is null) return;

        ShowStudioWindow();
        await Task.Delay(1200);

        if (_studioWindow is not null)
        {
            FluentChrome.CaptureWindow(_studioWindow, Path.Combine(outDir, "studio_dark.png"));

            string[] tabs = ["location", "calendar", "widgets"];
            for (int i = 0; i < tabs.Length; i++)
            {
                _studioWindow.SelectTab(i + 1);
                await Task.Delay(700);
                FluentChrome.CaptureWindow(_studioWindow, Path.Combine(outDir, $"studio_{tabs[i]}_dark.png"));
            }

            _studioWindow.SelectTab(0);
            ThemePaletteManager.ApplyTheme(AppThemeKind.FesAlabaster);
            _studioWindow.RefreshDashboard();
            await Task.Delay(900);
            FluentChrome.CaptureWindow(_studioWindow, Path.Combine(outDir, "studio_light.png"));

            ThemePaletteManager.ApplyTheme(_coordinator.Settings.Theme);
            _studioWindow.RefreshDashboard();
            await Task.Delay(500);
        }

        if (_coordinator.Settings.TaskbarWidgetEnabled)
        {
            await EnsureTaskbarWidgetAsync();
            await Task.Delay(1800);
            FluentChrome.CaptureTaskbarStrip(Path.Combine(outDir, "taskbar_strip.png"));

            if (_taskbarWidget is not null && _flyoutWindow is not null)
            {
                FluentChrome.TryGetNativeBounds(_taskbarWidget, out var b);
                _flyoutWindow.ShowAbovePill(b);
                await Task.Delay(700);
                FluentChrome.CaptureWindow(_flyoutWindow, Path.Combine(outDir, "taskbar_flyout.png"), 6);
                _flyoutWindow.HideFlyout();
            }
        }

        if (_desktopWidget is not null)
        {
            if (!_desktopWidget.IsVisible) _desktopWidget.Show();
            _desktopWidget.RefreshWidget();
            await Task.Delay(700);
            FluentChrome.CaptureWindow(_desktopWidget, Path.Combine(outDir, "desktop_widget.png"), 6);
        }

        var lockPreview = _coordinator.LockScreenService.RenderPreviewBitmap(
            _coordinator.TodaySchedule,
            _coordinator.Snapshot,
            _coordinator.Settings.Location,
            _coordinator.Settings.LockScreenPlacement,
            _coordinator.Settings.Language,
            includeSimulatedWindowsClock: true);

        var enc = new PngBitmapEncoder();
        enc.Frames.Add(BitmapFrame.Create(lockPreview));
        using var fs = File.Create(Path.Combine(outDir, "lockscreen_preview.png"));
        enc.Save(fs);
    }

    private void ToggleTaskbarWidget()
    {
        if (_coordinator is null) return;
        _coordinator.Settings.TaskbarWidgetEnabled = !_coordinator.Settings.TaskbarWidgetEnabled;
        _coordinator.SaveSettings();
        SyncTaskbarWidgetVisibility();
    }

    private void ToggleDesktopWidget()
    {
        if (_coordinator is null) return;
        _coordinator.Settings.DesktopWidgetEnabled = !_coordinator.Settings.DesktopWidgetEnabled;
        _coordinator.SaveSettings();
        SyncDesktopWidgetVisibility();
    }

    private async void SyncTaskbarWidgetVisibility()
    {
        if (_coordinator is null) return;
        if (_coordinator.Settings.TaskbarWidgetEnabled)
            await EnsureTaskbarWidgetAsync();
        else
            _taskbarWidget?.Hide();
    }

    private void SyncDesktopWidgetVisibility()
    {
        if (_coordinator is null || _desktopWidget is null) return;
        if (_coordinator.Settings.DesktopWidgetEnabled)
        {
            if (!_desktopWidget.IsVisible) _desktopWidget.Show();
            _desktopWidget.ApplyWindowFlags();
            _desktopWidget.RefreshWidget();
        }
        else
        {
            _desktopWidget.Hide();
        }
    }

    private void PerformCleanExit()
    {
        _ipcCts?.Cancel();
        _flyoutWindow?.Close();
        _taskbarWidget?.Close();
        _desktopWidget?.Close();
        _studioWindow?.ForceClose();
        _coordinator?.Dispose();
        _activateEvent?.Dispose();

        if (_singleInstanceMutex is not null)
        {
            try { _singleInstanceMutex.ReleaseMutex(); } catch { }
            _singleInstanceMutex.Dispose();
        }

        Shutdown(0);
    }
}
