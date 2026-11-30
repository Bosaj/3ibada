using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;
using System.Windows.Media;
using System.Windows.Media.Animation;
using Ibada.App.Services;
using Ibada.Core.Models;
using Ibada.Core.Services;

namespace Ibada.App.Windows;

public partial class TaskbarFlyoutWindow : Window
{
    private readonly AppCoordinator _coordinator;
    public event Action? OpenStudioRequested;

    public TaskbarFlyoutWindow(AppCoordinator coordinator)
    {
        InitializeComponent();
        _coordinator = coordinator;
        _coordinator.StateUpdated += () => RefreshContent(force: false);
        _coordinator.ThemeOrLanguageChanged += () => RefreshContent(force: false);
    }

    public void ShowAbovePill(Rect pillBounds)
    {
        Show();
        RefreshContent(force: true);
        UpdateLayout();

        var work = SystemParameters.WorkArea;
        double targetLeft = pillBounds.Left + (pillBounds.Width - ActualWidth) / 2.0;
        targetLeft = Math.Clamp(targetLeft, work.Left + 8, work.Right - ActualWidth - 8);
        double targetTop = Math.Max(work.Top + 8, pillBounds.Top - ActualHeight - 4);

        Left = targetLeft;
        Top = targetTop;

        _coordinator.SetInteractiveSurfaceVisible(true);
        Activate();

        // Crisp 160ms ease-out entrance per Emil Kowalski framework
        RootCard.Opacity = 0.0;
        SlideTransform.Y = 10.0;
        var ease = new CubicEase { EasingMode = EasingMode.EaseOut };
        RootCard.BeginAnimation(OpacityProperty, new DoubleAnimation(0, 1, TimeSpan.FromMilliseconds(160)) { EasingFunction = ease });
        SlideTransform.BeginAnimation(TranslateTransform.YProperty, new DoubleAnimation(10, 0, TimeSpan.FromMilliseconds(160)) { EasingFunction = ease });
    }

    public void RefreshContent(bool force = false)
    {
        if (!force && !IsVisible) return;
        if (!Dispatcher.CheckAccess())
        {
            Dispatcher.BeginInvoke(() => RefreshContent(force));
            return;
        }

        var settings = _coordinator.Settings;
        var today = _coordinator.TodaySchedule;
        var snap = _coordinator.Snapshot;
        string lang = settings.Language;

        FlowDirection = LocalizationService.IsRtl(lang) ? FlowDirection.RightToLeft : FlowDirection.LeftToRight;
        FlyoutCityText.Text = $"{LocalizationService.CityDisplay(settings.Location, lang)}, {settings.Location.CountryName}";
        FlyoutHijriText.Text = LocalizationService.IsRtl(lang) ? today.Hijri.FormatArabic() : today.Hijri.FormatLatin();
        FlyoutSourceTag.Text = today.Source switch
        {
            ScheduleDataSource.OfficialMoroccoHabous => "HABOUS MA",
            ScheduleDataSource.AlAdhanGlobalApi => "ALADHAN",
            _ => "OFFLINE"
        };

        HeroEyebrowText.Text = LocalizationService.Get("NextPrayer", lang);
        HeroNextNameText.Text = $"{LocalizationService.PrayerName(snap.NextPrayer, lang)} · {LocalizationService.FormatTime(snap.NextPrayerTime, settings.Use24HourFormat)}";
        HeroCountdownText.Text = PrayerCountdownEngine.FormatCountdown(snap.Remaining, includeSeconds: true);
        OpenStudioBtn.Content = $"{LocalizationService.Get("OpenStudio", lang)}  ↗";

        PrayersStack.Children.Clear();
        PrayerKind[] all = [PrayerKind.Fajr, PrayerKind.Chorouq, PrayerKind.Dhuhr, PrayerKind.Asr, PrayerKind.Maghrib, PrayerKind.Isha];

        var emeraldBrush = (Brush)Application.Current.Resources["AccentEmeraldBrightBrush"];
        var emeraldSoft = (Brush)Application.Current.Resources["AccentEmeraldSoftBrush"];
        var primaryText = (Brush)Application.Current.Resources["PrimaryTextBrush"];
        var secondaryText = (Brush)Application.Current.Resources["SecondaryTextBrush"];
        var monoFont = (FontFamily)Application.Current.Resources["MonoFont"];

        foreach (var kind in all)
        {
            bool isNext = kind == snap.NextPrayer;
            var rowBorder = new Border
            {
                CornerRadius = new CornerRadius(10),
                Padding = new Thickness(12, 7, 12, 7),
                Margin = new Thickness(0, 1.5, 0, 1.5),
                Background = isNext ? emeraldSoft : Brushes.Transparent,
                BorderBrush = isNext ? emeraldBrush : Brushes.Transparent,
                BorderThickness = new Thickness(isNext ? 1 : 0)
            };

            var grid = new Grid();
            grid.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
            grid.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });

            var nameBlock = new TextBlock
            {
                Text = isNext ? $"۞  {LocalizationService.PrayerName(kind, lang)}" : LocalizationService.PrayerName(kind, lang),
                Foreground = isNext ? emeraldBrush : secondaryText,
                FontWeight = isNext ? FontWeights.Bold : FontWeights.Medium,
                FontSize = 13,
                VerticalAlignment = VerticalAlignment.Center
            };

            var timeBlock = new TextBlock
            {
                Text = LocalizationService.FormatTime(today.GetTime(kind), settings.Use24HourFormat),
                Foreground = isNext ? emeraldBrush : primaryText,
                FontFamily = monoFont,
                FontWeight = isNext ? FontWeights.Bold : FontWeights.SemiBold,
                FontSize = 13.5,
                VerticalAlignment = VerticalAlignment.Center
            };
            Grid.SetColumn(timeBlock, 1);

            grid.Children.Add(nameBlock);
            grid.Children.Add(timeBlock);
            rowBorder.Child = grid;
            PrayersStack.Children.Add(rowBorder);
        }
    }

    private void OnWindowDeactivated(object? sender, EventArgs e)
    {
        HideFlyout();
    }

    private void OnWindowKeyDown(object sender, KeyEventArgs e)
    {
        if (e.Key == Key.Escape)
            HideFlyout();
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
        QuickSyncLockBtn.Content = "⏳...";
        var res = await _coordinator.ForceSyncLockScreenAsync();
        QuickSyncLockBtn.Content = res.Applied ? "✓ Synced" : "✓ Saved";
    }

    protected override void OnClosed(EventArgs e)
    {
        base.OnClosed(e);
    }
}
