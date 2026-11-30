using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;
using System.Windows.Media;
using Ibada.App.Native;
using Ibada.App.Services;
using Ibada.Core.Models;
using Ibada.Core.Services;
using WindowBackdropType = Wpf.Ui.Controls.WindowBackdropType;

namespace Ibada.App.Windows;

public partial class DesktopWidgetWindow : Window
{
    private readonly AppCoordinator _coordinator;
    public event Action? OpenStudioRequested;

    public DesktopWidgetWindow(AppCoordinator coordinator)
    {
        InitializeComponent();
        _coordinator = coordinator;

        SourceInitialized += (_, _) =>
        {
            FluentChrome.Apply(this, WindowBackdropType.Acrylic);
            ApplyWindowFlags();
        };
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
        Win32TaskbarInterop.ApplyToolWindowStyle(this, noActivate: true, clickThrough: _coordinator.Settings.DesktopWidgetLocked);
        OuterShell.Opacity = Math.Clamp(_coordinator.Settings.DesktopWidgetOpacity, 0.5, 1.0);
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

        FlowDirection = LocalizationService.IsRtl(lang) ? FlowDirection.RightToLeft : FlowDirection.LeftToRight;
        OuterShell.Opacity = Math.Clamp(s.DesktopWidgetOpacity, 0.5, 1.0);
        WidgetCityText.Text = LocalizationService.CityDisplay(s.Location, lang);
        WidgetHijriText.Text = LocalizationService.IsRtl(lang)
            ? today.Hijri.FormatArabic()
            : $"{today.Hijri.Day} {today.Hijri.MonthNameLatn} {today.Hijri.Year}";

        WidgetNextLabel.Text = LocalizationService.Get("NextPrayer", lang);
        WidgetNextPrayerText.Text = $"{LocalizationService.PrayerName(snap.NextPrayer, lang)} {LocalizationService.FormatTime(snap.NextPrayerTime, s.Use24HourFormat)}";
        WidgetCountdownText.Text = LocalizationService.Remaining(snap.Remaining, lang);

        MiniScheduleGrid.Children.Clear();
        PrayerKind[] cols = [PrayerKind.Fajr, PrayerKind.Chorouq, PrayerKind.Dhuhr, PrayerKind.Asr, PrayerKind.Maghrib, PrayerKind.Isha];

        var primary = (Brush)Application.Current.Resources["PrimaryTextBrush"];
        var muted = (Brush)Application.Current.Resources["MutedTextBrush"];
        var accent = (Brush)Application.Current.Resources["AccentEmeraldBrush"];
        var accentText = (Brush)Application.Current.Resources["AccentEmeraldBrightBrush"];

        foreach (var kind in cols)
        {
            bool active = kind == snap.NextPrayer;
            var stack = new StackPanel { HorizontalAlignment = HorizontalAlignment.Center };
            stack.Children.Add(new TextBlock
            {
                Text = ShortPrayerLabel(kind, lang),
                Foreground = active ? accentText : muted,
                FontSize = 11,
                FontWeight = active ? FontWeights.SemiBold : FontWeights.Normal,
                HorizontalAlignment = HorizontalAlignment.Center
            });
            stack.Children.Add(new TextBlock
            {
                Text = LocalizationService.FormatTime(today.GetTime(kind), true),
                Foreground = primary,
                FontSize = 13,
                FontWeight = active ? FontWeights.SemiBold : FontWeights.Normal,
                Margin = new Thickness(0, 3, 0, 5),
                HorizontalAlignment = HorizontalAlignment.Center
            });
            stack.Children.Add(new Border
            {
                Height = 2,
                Width = 22,
                CornerRadius = new CornerRadius(1),
                Background = active ? accent : Brushes.Transparent
            });
            MiniScheduleGrid.Children.Add(stack);
        }
    }

    private static string ShortPrayerLabel(PrayerKind k, string lang)
    {
        if (LocalizationService.IsRtl(lang) || lang == "fr")
            return LocalizationService.PrayerName(k, lang).Replace("Al-", "").Replace("Ad-", "");

        return k switch
        {
            PrayerKind.Chorouq => "Sunrise",
            _ => LocalizationService.PrayerName(k, lang)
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
        var open = new MenuItem { Header = "Open 3ibada" };
        open.Click += (_, _) => OpenStudioRequested?.Invoke();

        var lockItem = new MenuItem { Header = "Lock position", IsCheckable = true, IsChecked = _coordinator.Settings.DesktopWidgetLocked };
        lockItem.Click += (_, _) =>
        {
            _coordinator.Settings.DesktopWidgetLocked = lockItem.IsChecked;
            _coordinator.SaveSettings();
            ApplyWindowFlags();
        };

        var hide = new MenuItem { Header = "Hide widget" };
        hide.Click += (_, _) =>
        {
            _coordinator.Settings.DesktopWidgetEnabled = false;
            _coordinator.SaveSettings();
            Hide();
        };

        menu.Items.Add(open);
        menu.Items.Add(lockItem);
        menu.Items.Add(new Separator());
        menu.Items.Add(hide);
        menu.IsOpen = true;
    }

    protected override void OnClosed(EventArgs e)
    {
        _coordinator.StateUpdated -= RefreshWidget;
        _coordinator.ThemeOrLanguageChanged -= RefreshWidget;
        base.OnClosed(e);
    }
}
