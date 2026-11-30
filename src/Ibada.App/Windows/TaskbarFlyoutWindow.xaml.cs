using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;
using System.Windows.Media;
using System.Windows.Media.Animation;
using Ibada.App.Native;
using Ibada.App.Services;
using Ibada.Core.Models;
using Ibada.Core.Services;
using WindowBackdropType = Wpf.Ui.Controls.WindowBackdropType;

namespace Ibada.App.Windows;

public partial class TaskbarFlyoutWindow : Window
{
    private readonly AppCoordinator _coordinator;
    public event Action? OpenStudioRequested;

    public TaskbarFlyoutWindow(AppCoordinator coordinator)
    {
        InitializeComponent();
        _coordinator = coordinator;
        SourceInitialized += (_, _) => FluentChrome.Apply(this, WindowBackdropType.Acrylic);
        _coordinator.StateUpdated += () => RefreshContent(false);
        _coordinator.ThemeOrLanguageChanged += () => RefreshContent(false);
    }

    public void ShowAbovePill(Rect pillBounds)
    {
        Show();
        RefreshContent(true);
        UpdateLayout();

        // Same placement as native Windows 11 flyouts: 12 px above the taskbar, kept on screen.
        var work = SystemParameters.WorkArea;
        double anchor = pillBounds.IsEmpty ? work.Right - 40 : pillBounds.Left + pillBounds.Width / 2.0;
        Left = Math.Clamp(anchor - ActualWidth / 2.0, work.Left + 12, work.Right - ActualWidth - 12);
        Top = work.Bottom - ActualHeight - 12;

        _coordinator.SetInteractiveSurfaceVisible(true);
        Activate();

        // Short ease-out entrance.
        var ease = new CubicEase { EasingMode = EasingMode.EaseOut };
        RootCard.BeginAnimation(OpacityProperty, new DoubleAnimation(0, 1, TimeSpan.FromMilliseconds(150)) { EasingFunction = ease });
        SlideTransform.BeginAnimation(TranslateTransform.YProperty, new DoubleAnimation(8, 0, TimeSpan.FromMilliseconds(150)) { EasingFunction = ease });
    }

    public void RefreshContent(bool force = false)
    {
        if (!force && !IsVisible) return;
        if (!Dispatcher.CheckAccess())
        {
            Dispatcher.BeginInvoke(() => RefreshContent(force));
            return;
        }

        var s = _coordinator.Settings;
        var today = _coordinator.TodaySchedule;
        var snap = _coordinator.Snapshot;
        string lang = s.Language;

        FlowDirection = LocalizationService.IsRtl(lang) ? FlowDirection.RightToLeft : FlowDirection.LeftToRight;
        FlyoutCityText.Text = $"{LocalizationService.CityDisplay(s.Location, lang)}, {s.Location.CountryName}";
        FlyoutHijriText.Text = LocalizationService.IsRtl(lang) ? today.Hijri.FormatArabic() : today.Hijri.FormatLatin();
        FlyoutSourceTag.Text = today.Source switch
        {
            ScheduleDataSource.OfficialMoroccoHabous => "Habous",
            ScheduleDataSource.AlAdhanGlobalApi => "AlAdhan",
            _ => "Offline"
        };

        HeroEyebrowText.Text = LocalizationService.Get("NextPrayer", lang);
        HeroNextNameText.Text = $"{LocalizationService.PrayerName(snap.NextPrayer, lang)} Â· {LocalizationService.FormatTime(snap.NextPrayerTime, s.Use24HourFormat)}";
        HeroCountdownText.Text = LocalizationService.Remaining(snap.Remaining, lang);
        OpenStudioBtn.Content = LocalizationService.Get("OpenStudio", lang);

        PrayersStack.Children.Clear();
        PrayerKind[] all = [PrayerKind.Fajr, PrayerKind.Chorouq, PrayerKind.Dhuhr, PrayerKind.Asr, PrayerKind.Maghrib, PrayerKind.Isha];

        var accent = (Brush)Application.Current.Resources["AccentEmeraldBrightBrush"];
        var accentBar = (Brush)Application.Current.Resources["AccentEmeraldBrush"];
        var primary = (Brush)Application.Current.Resources["PrimaryTextBrush"];
        var secondary = (Brush)Application.Current.Resources["SecondaryTextBrush"];

        foreach (var kind in all)
        {
            bool isNext = kind == snap.NextPrayer;

            var grid = new Grid { Margin = new Thickness(0, 5, 0, 5) };
            grid.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(3) });
            grid.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
            grid.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });

            grid.Children.Add(new Border
            {
                Background = isNext ? accentBar : Brushes.Transparent,
                CornerRadius = new CornerRadius(1.5),
                Margin = new Thickness(0, 1, 0, 1)
            });

            var name = new TextBlock
            {
                Text = LocalizationService.PrayerName(kind, lang),
                Foreground = isNext ? primary : secondary,
                FontWeight = isNext ? FontWeights.SemiBold : FontWeights.Normal,
                FontSize = 14,
                Margin = new Thickness(12, 0, 0, 0)
            };
            Grid.SetColumn(name, 1);
            grid.Children.Add(name);

            var time = new TextBlock
            {
                Text = LocalizationService.FormatTime(today.GetTime(kind), s.Use24HourFormat),
                Foreground = isNext ? accent : primary,
                FontWeight = isNext ? FontWeights.SemiBold : FontWeights.Normal,
                FontSize = 14
            };
            Grid.SetColumn(time, 2);
            grid.Children.Add(time);

            PrayersStack.Children.Add(grid);
        }
    }

    private void OnWindowDeactivated(object? sender, EventArgs e) => HideFlyout();

    private void OnWindowKeyDown(object sender, KeyEventArgs e)
    {
        if (e.Key == Key.Escape) HideFlyout();
    }

    public void HideFlyout()
    {
        if (!IsVisible) return;
        Hide();
        _coordinator.SetInteractiveSurfaceVisible(Application.Current.MainWindow?.IsVisible == true);
    }

    private void OnOpenStudioClick(object sender, RoutedEventArgs e)
    {
        HideFlyout();
        OpenStudioRequested?.Invoke();
    }

    private async void OnQuickSyncLockClick(object sender, RoutedEventArgs e)
    {
        QuickSyncLockBtn.Content = "Syncingâ€¦";
        var res = await _coordinator.ForceSyncLockScreenAsync();
        QuickSyncLockBtn.Content = res.Applied ? "Lock screen updated" : "Saved";
    }
}
