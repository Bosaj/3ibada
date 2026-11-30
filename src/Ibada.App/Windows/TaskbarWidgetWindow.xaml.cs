using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;
using System.Windows.Interop;
using System.Windows.Threading;
using Ibada.App.Native;
using Ibada.App.Services;
using Ibada.Core.Services;

namespace Ibada.App.Windows;

public partial class TaskbarWidgetWindow : Window
{
    private readonly AppCoordinator _coordinator;
    private readonly DispatcherTimer _shellWatchTimer;
    private bool _isDraggingOffset;
    private Point _dragStartScreen;
    private int _dragStartOffset;

    public event Action<Rect>? FlyoutToggleRequested;
    public event Action? OpenStudioRequested;

    public TaskbarWidgetWindow(AppCoordinator coordinator)
    {
        InitializeComponent();
        _coordinator = coordinator;

        SourceInitialized += OnSourceInitialized;
        Loaded += (_, _) =>
        {
            RefreshDisplay();
            RepositionOnTaskbar();
        };

        _coordinator.StateUpdated += RefreshDisplay;
        _coordinator.ThemeOrLanguageChanged += RefreshDisplay;

        // Lightweight 5-second shell Z-order & fullscreen-game check (0.00% CPU)
        _shellWatchTimer = new DispatcherTimer(DispatcherPriority.Background)
        {
            Interval = TimeSpan.FromSeconds(5)
        };
        _shellWatchTimer.Tick += (_, _) => MaintainTaskbarPresence();
        _shellWatchTimer.Start();
    }

    private void OnSourceInitialized(object? sender, EventArgs e)
    {
        Win32TaskbarInterop.ApplyToolWindowStyle(this, noActivate: true);
        RepositionOnTaskbar();
    }

    public void RefreshDisplay()
    {
        if (!Dispatcher.CheckAccess())
        {
            Dispatcher.BeginInvoke(RefreshDisplay);
            return;
        }

        var snap = _coordinator.Snapshot;
        var settings = _coordinator.Settings;

        PrayerNameText.Text = LocalizationService.PrayerName(snap.NextPrayer, settings.Language);
        PrayerTimeText.Text = LocalizationService.FormatTime(snap.NextPrayerTime, settings.Use24HourFormat);
        PrayerTimeText.Visibility = settings.TaskbarCompactMode ? Visibility.Collapsed : Visibility.Visible;

        Width = settings.TaskbarCompactMode ? 172 : 226;
        CountdownText.Text = PrayerCountdownEngine.FormatCountdown(
            snap.Remaining,
            includeSeconds: snap.Remaining.TotalSeconds <= 60);

        ProgressFill.Width = Math.Max(6.0, (Width - 8.0) * snap.ProgressRatio);
        RepositionOnTaskbar();
    }

    public void RepositionOnTaskbar()
    {
        if (!IsLoaded) return;
        var (left, top, height) = Win32TaskbarInterop.ComputeTaskbarPillSlot(
            this,
            Width,
            _coordinator.Settings.TaskbarRightOffsetPx);

        Left = left;
        Top = top;
        Height = height;
        Win32TaskbarInterop.AssertTopmostNoActivate(this);
    }

    private void MaintainTaskbarPresence()
    {
        if (!_coordinator.Settings.TaskbarWidgetEnabled)
        {
            if (IsVisible) Hide();
            return;
        }

        var hwnd = new WindowInteropHelper(this).Handle;
        if (Win32TaskbarInterop.IsForegroundFullscreenApp(hwnd))
        {
            if (IsVisible) Hide();
            return;
        }

        if (!IsVisible) Show();
        RepositionOnTaskbar();
    }

    private void OnPillLeftClick(object sender, MouseButtonEventArgs e)
    {
        if (_isDraggingOffset)
        {
            _isDraggingOffset = false;
            OuterCapsule.ReleaseMouseCapture();
            _coordinator.SaveSettings();
            return;
        }

        FlyoutToggleRequested?.Invoke(new Rect(Left, Top, Width, Height));
    }

    private void OnPillMouseDown(object sender, MouseButtonEventArgs e)
    {
        if (Keyboard.Modifiers.HasFlag(ModifierKeys.Shift))
        {
            _isDraggingOffset = true;
            _dragStartScreen = PointToScreen(e.GetPosition(this));
            _dragStartOffset = _coordinator.Settings.TaskbarRightOffsetPx;
            OuterCapsule.CaptureMouse();
            e.Handled = true;
        }
    }

    private void OnPillMouseMove(object sender, MouseEventArgs e)
    {
        if (!_isDraggingOffset || e.LeftButton != MouseButtonState.Pressed) return;
        var currentScreen = PointToScreen(e.GetPosition(this));
        double deltaX = _dragStartScreen.X - currentScreen.X;
        _coordinator.Settings.TaskbarRightOffsetPx = Math.Clamp(_dragStartOffset + (int)deltaX, 0, 700);
        RepositionOnTaskbar();
    }

    private void OnPillRightClick(object sender, MouseButtonEventArgs e)
    {
        var menu = new ContextMenu();
        var openStudio = new MenuItem { Header = "۞  Open 3ibada Studio", FontWeight = FontWeights.SemiBold };
        openStudio.Click += (_, _) => OpenStudioRequested?.Invoke();

        var compactToggle = new MenuItem
        {
            Header = "Compact Pill Mode",
            IsCheckable = true,
            IsChecked = _coordinator.Settings.TaskbarCompactMode
        };
        compactToggle.Click += (_, _) =>
        {
            _coordinator.Settings.TaskbarCompactMode = compactToggle.IsChecked;
            _coordinator.SaveSettings();
            RefreshDisplay();
        };

        var hideItem = new MenuItem { Header = "Hide Taskbar Pill (Re-enable in Tray/Studio)" };
        hideItem.Click += (_, _) =>
        {
            _coordinator.Settings.TaskbarWidgetEnabled = false;
            _coordinator.SaveSettings();
            Hide();
        };

        menu.Items.Add(openStudio);
        menu.Items.Add(new Separator());
        menu.Items.Add(compactToggle);
        menu.Items.Add(hideItem);
        menu.IsOpen = true;
    }

    protected override void OnClosed(EventArgs e)
    {
        _shellWatchTimer.Stop();
        _coordinator.StateUpdated -= RefreshDisplay;
        _coordinator.ThemeOrLanguageChanged -= RefreshDisplay;
        base.OnClosed(e);
    }
}
