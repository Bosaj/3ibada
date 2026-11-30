using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;
using System.Windows.Media;
using Deskband11Lib.Core;
using Deskband11Lib.Wpf;
using Ibada.App.Native;
using Ibada.App.Services;
using Microsoft.Win32;

namespace Ibada.App.Windows;

/// <summary>
/// Taskbar widget. Deskband11Lib parents this window to the Windows 11 taskbar and keeps it in the free gap
/// before the notification area (UI Automation measured), so it can never cover app icons or the tray.
/// </summary>
public partial class TaskbarWidgetWindow : Window
{
    private readonly AppCoordinator _coordinator;
    private bool _attached;

    public TaskbarContentHost Host { get; }

    public event Action<Rect>? FlyoutToggleRequested;
    public event Action? OpenStudioRequested;
    public event Action? RecreationRequired;

    public TaskbarWidgetWindow(AppCoordinator coordinator)
    {
        InitializeComponent();
        _coordinator = coordinator;

        Host = new TaskbarContentHost(this, (FrameworkElement)Content, new TaskbarContentHostOptions
        {
            PreferredWidth = Width,
            PreferredHeight = 48,
            Placement = TaskbarContentPlacement.BeforeNotificationArea,
            AnimateLayoutChanges = false
        });
        Host.TaskbarWindowRecreationRequired += (_, _) => RecreationRequired?.Invoke();

        _coordinator.StateUpdated += RefreshDisplay;
        _coordinator.ThemeOrLanguageChanged += RefreshDisplay;
        RefreshDisplay();
    }

    public async Task AttachAndShowAsync()
    {
        if (!_attached)
        {
            await Host.AttachWhenLayoutReadyAsync();
            _attached = true;
        }
        if (!IsVisible) Show();
    }

    public void RefreshDisplay()
    {
        if (!Dispatcher.CheckAccess())
        {
            Dispatcher.BeginInvoke(RefreshDisplay);
            return;
        }

        var snap = _coordinator.Snapshot;
        var s = _coordinator.Settings;
        string lang = s.Language;

        // Follow the taskbar (system) theme, not the app theme.
        bool lightTaskbar = IsTaskbarLight();
        var fg = new SolidColorBrush(lightTaskbar ? Color.FromRgb(0x1B, 0x1B, 0x1B) : Colors.White);
        PrayerNameText.Foreground = fg;
        PrayerTimeText.Foreground = fg;
        CountdownText.Foreground = fg;

        PrayerNameText.Text = LocalizationService.PrayerName(snap.NextPrayer, lang);
        PrayerTimeText.Text = LocalizationService.FormatTime(snap.NextPrayerTime, s.Use24HourFormat);
        PrayerTimeText.Visibility = s.TaskbarCompactMode ? Visibility.Collapsed : Visibility.Visible;
        CountdownText.Text = LocalizationService.Remaining(snap.Remaining, lang);
        FlowDirection = LocalizationService.IsRtl(lang) ? FlowDirection.RightToLeft : FlowDirection.LeftToRight;
    }

    private static bool IsTaskbarLight()
    {
        try
        {
            using var k = Registry.CurrentUser.OpenSubKey(@"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize");
            return k?.GetValue("SystemUsesLightTheme") is int v && v == 1;
        }
        catch { return false; }
    }

    private void OnRootMouseEnter(object sender, MouseEventArgs e) =>
        Root.Background = new SolidColorBrush(IsTaskbarLight() ? Color.FromArgb(0x18, 0, 0, 0) : Color.FromArgb(0x1C, 255, 255, 255));

    private void OnRootMouseLeave(object sender, MouseEventArgs e) =>
        Root.Background = new SolidColorBrush(Color.FromArgb(0x01, 0x80, 0x80, 0x80));

    private void OnRootClick(object sender, MouseButtonEventArgs e)
    {
        FluentChrome.TryGetNativeBounds(this, out var bounds);
        FlyoutToggleRequested?.Invoke(bounds);
    }

    private void OnRootRightClick(object sender, MouseButtonEventArgs e)
    {
        var menu = new ContextMenu();

        var open = new MenuItem { Header = "Open 3ibada" };
        open.Click += (_, _) => OpenStudioRequested?.Invoke();

        var compact = new MenuItem { Header = "Compact", IsCheckable = true, IsChecked = _coordinator.Settings.TaskbarCompactMode };
        compact.Click += (_, _) =>
        {
            _coordinator.Settings.TaskbarCompactMode = compact.IsChecked;
            _coordinator.SaveSettings();
            RefreshDisplay();
        };

        var hide = new MenuItem { Header = "Hide from taskbar" };
        hide.Click += (_, _) =>
        {
            _coordinator.Settings.TaskbarWidgetEnabled = false;
            _coordinator.SaveSettings();
            Hide();
        };

        menu.Items.Add(open);
        menu.Items.Add(compact);
        menu.Items.Add(new Separator());
        menu.Items.Add(hide);
        menu.IsOpen = true;
    }

    protected override void OnClosed(EventArgs e)
    {
        _coordinator.StateUpdated -= RefreshDisplay;
        _coordinator.ThemeOrLanguageChanged -= RefreshDisplay;
        try { Host.Dispose(); } catch { }
        base.OnClosed(e);
    }
}
