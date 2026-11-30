using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;
using System.Windows.Media;
using Ibada.App.Native;
using Ibada.App.Services;
using Ibada.Core.Models;
using Ibada.Core.Services;

namespace Ibada.App.Windows;

public partial class DesktopWidgetWindow : Window
{
    private readonly AppCoordinator _coordinator;
    public event Action? OpenStudioRequested;

    public DesktopWidgetWindow(AppCoordinator coordinator)
    {
        InitializeComponent();
        _coordinator = coordinator;

        SourceInitialized += (_, _) => ApplyWindowFlags();
        Loaded += (_, _) =>
        {
            RestorePosition();
            RefreshWidget();
        };

        _coordinator.StateUpdated += RefreshWidget;
        _coordinator.ThemeOrLanguageChanged += RefreshWidget;
    }

    public void ApplyWindowFlags()
    {
        Win32TaskbarInterop.ApplyToolWindowStyle(
            this,
            noActivate: true,
            clickThrough: _coordinator.Settings.DesktopWidgetLocked);
        OuterShell.Opacity = Math.Clamp(_coordinator.Settings.DesktopWidgetOpacity, 0.45, 1.0);
    }

    private void RestorePosition()
    {
        var s = _coordinator.Settings;
        var work = SystemParameters.WorkArea;
        Left = s.DesktopWidgetLeft ?? (work.Right - Width - 28);
        Top = s.DesktopWidgetTop ?? (work.Top + 28);
    }

    public void RefreshWidget()
    {
        if (!Dispatcher.CheckAccess())
        {
            Dispatcher.BeginInvoke(RefreshWidget);
            return;
        }

        var s = _coordinator.Settings;
        var today = _coordinator.TodaySchedule;
        var snap = _coordinator.Snapshot;
        string lang = s.Language;

        OuterShell.Opacity = Math.Clamp(s.DesktopWidgetOpacity, 0.45, 1.0);
        WidgetCityText.Text = LocalizationService.CityDisplay(s.Location, lang);
        WidgetHijriText.Text = LocalizationService.IsRtl(lang)
            ? today.Hijri.FormatArabic()
            : $"{today.Hijri.Day} {today.Hijri.MonthNameLatn} {today.Hijri.Year}";

        WidgetNextLabel.Text = LocalizationService.Get("NextPrayer", lang);
        WidgetNextPrayerText.Text = $"{LocalizationService.PrayerName(snap.NextPrayer, lang)} · {today.GetTime(snap.NextPrayer):HH:mm}";
        WidgetCountdownText.Text = PrayerCountdownEngine.FormatCountdown(
            snap.Remaining,
            includeSeconds: snap.Remaining.TotalSeconds <= 60);

        MiniScheduleGrid.Children.Clear();
        PrayerKind[] cols = [PrayerKind.Fajr, PrayerKind.Chorouq, PrayerKind.Dhuhr, PrayerKind.Asr, PrayerKind.Maghrib, PrayerKind.Isha];
        var monoFont = (FontFamily)Application.Current.Resources["MonoFont"];

        foreach (var kind in cols)
        {
            bool active = kind == snap.NextPrayer;
            var cell = new Border
            {
                CornerRadius = new CornerRadius(9),
                Padding = new Thickness(2, 6, 2, 6),
                Margin = new Thickness(1.5, 0, 1.5, 0),
                Background = active
                    ? new SolidColorBrush(Color.FromArgb(46, 16, 185, 129))
                    : Brushes.Transparent,
                BorderBrush = active
                    ? new SolidColorBrush(Color.FromArgb(140, 52, 211, 153))
                    : Brushes.Transparent,
                BorderThickness = new Thickness(active ? 1 : 0)
            };

            var stack = new StackPanel { HorizontalAlignment = HorizontalAlignment.Center };
            stack.Children.Add(new TextBlock
            {
                Text = ShortPrayerLabel(kind, lang),
                Foreground = new SolidColorBrush(active ? Color.FromRgb(110, 231, 183) : Color.FromRgb(148, 163, 184)),
                FontSize = 9.5,
                FontWeight = active ? FontWeights.Bold : FontWeights.Medium,
                HorizontalAlignment = HorizontalAlignment.Center
            });
            stack.Children.Add(new TextBlock
            {
                Text = today.GetTime(kind).ToString("HH:mm"),
                Foreground = new SolidColorBrush(active ? Colors.White : Color.FromRgb(226, 232, 240)),
                FontFamily = monoFont,
                FontSize = 11,
                FontWeight = FontWeights.SemiBold,
                Margin = new Thickness(0, 3, 0, 0),
                HorizontalAlignment = HorizontalAlignment.Center
            });

            cell.Child = stack;
            MiniScheduleGrid.Children.Add(cell);
        }
    }

    private static string ShortPrayerLabel(PrayerKind k, string lang)
    {
        if (LocalizationService.IsRtl(lang))
            return LocalizationService.PrayerName(k, lang);

        return k switch
        {
            PrayerKind.Fajr => "Fajr",
            PrayerKind.Chorouq => "Shrq",
            PrayerKind.Dhuhr => "Dhuhr",
            PrayerKind.Asr => "Asr",
            PrayerKind.Maghrib => "Mghrb",
            PrayerKind.Isha => "Isha",
            _ => k.ToString()
        };
    }

    private void OnCardMouseDown(object sender, MouseButtonEventArgs e)
    {
        if (_coordinator.Settings.DesktopWidgetLocked) return;
        if (e.ClickCount == 2)
        {
            OpenStudioRequested?.Invoke();
            return;
        }

        if (e.LeftButton == MouseButtonState.Pressed)
        {
            DragMove();
            _coordinator.Settings.DesktopWidgetLeft = Left;
            _coordinator.Settings.DesktopWidgetTop = Top;
            _coordinator.SaveSettings();
        }
    }

    private void OnCardRightClick(object sender, MouseButtonEventArgs e)
    {
        var menu = new ContextMenu();
        var openItem = new MenuItem { Header = "۞  Open 3ibada Studio", FontWeight = FontWeights.SemiBold };
        openItem.Click += (_, _) => OpenStudioRequested?.Invoke();

        var lockItem = new MenuItem
        {
            Header = "Lock Position (Click-Through)",
            IsCheckable = true,
            IsChecked = _coordinator.Settings.DesktopWidgetLocked
        };
        lockItem.Click += (_, _) =>
        {
            _coordinator.Settings.DesktopWidgetLocked = lockItem.IsChecked;
            _coordinator.SaveSettings();
            ApplyWindowFlags();
        };

        var hideItem = new MenuItem { Header = "Hide Desktop Widget" };
        hideItem.Click += (_, _) =>
        {
            _coordinator.Settings.DesktopWidgetEnabled = false;
            _coordinator.SaveSettings();
            Hide();
        };

        menu.Items.Add(openItem);
        menu.Items.Add(lockItem);
        menu.Items.Add(hideItem);
        menu.IsOpen = true;
    }

    protected override void OnClosed(EventArgs e)
    {
        _coordinator.StateUpdated -= RefreshWidget;
        _coordinator.ThemeOrLanguageChanged -= RefreshWidget;
        base.OnClosed(e);
    }
}
