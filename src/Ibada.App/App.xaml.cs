using System.IO;
using System.Threading;
using System.Windows;
using System.Windows.Media;
using System.Windows.Media.Imaging;
using Ibada.App.Services;
using Ibada.App.Windows;
using Ibada.Core.Models;

namespace Ibada.App;

public partial class App : Application
{
    private Mutex? _singleInstanceMutex;
    private AppCoordinator? _coordinator;
    private TaskbarWidgetWindow? _taskbarWidget;
    private TaskbarFlyoutWindow? _flyoutWindow;
    private DesktopWidgetWindow? _desktopWidget;
    private MainWindow? _studioWindow;

    protected override async void OnStartup(StartupEventArgs e)
    {
        base.OnStartup(e);

        _singleInstanceMutex = new Mutex(true, @"Local\IbadaSalatCompanionSingleton_v1", out bool createdNew);
        if (!createdNew)
        {
            Shutdown(0);
            return;
        }

        _coordinator = new AppCoordinator();
        ThemePaletteManager.ApplyTheme(_coordinator.Settings.Theme);

        // Wire System Tray events
        _coordinator.TrayService.OpenStudioRequested += ShowStudioWindow;
        _coordinator.TrayService.ToggleTaskbarWidgetRequested += ToggleTaskbarWidget;
        _coordinator.TrayService.ToggleDesktopWidgetRequested += ToggleDesktopWidget;
        _coordinator.TrayService.SyncLockScreenRequested += async () => await _coordinator.ForceSyncLockScreenAsync();
        _coordinator.TrayService.ExitRequested += PerformCleanExit;

        _coordinator.AdhanBannerTriggered += (title, body, _) =>
        {
            Dispatcher.BeginInvoke(() =>
            {
                var banner = new AdhanBannerWindow(_coordinator, title, body);
                banner.Show();
            });
        };

        // Initialize Taskbar Pill & Flyout
        _flyoutWindow = new TaskbarFlyoutWindow(_coordinator);
        _flyoutWindow.OpenStudioRequested += ShowStudioWindow;

        _taskbarWidget = new TaskbarWidgetWindow(_coordinator);
        _taskbarWidget.OpenStudioRequested += ShowStudioWindow;
        _taskbarWidget.FlyoutToggleRequested += bounds =>
        {
            if (_flyoutWindow.IsVisible)
                _flyoutWindow.HideFlyout();
            else
                _flyoutWindow.ShowAbovePill(bounds);
        };

        if (_coordinator.Settings.TaskbarWidgetEnabled)
            _taskbarWidget.Show();

        // Initialize Desktop Floating Widget
        _desktopWidget = new DesktopWidgetWindow(_coordinator);
        _desktopWidget.OpenStudioRequested += ShowStudioWindow;
        if (_coordinator.Settings.DesktopWidgetEnabled)
            _desktopWidget.Show();

        bool startInBackground = e.Args.Any(a =>
            string.Equals(a, "--background", StringComparison.OrdinalIgnoreCase) ||
            string.Equals(a, "--minimized", StringComparison.OrdinalIgnoreCase));

        if (!startInBackground)
        {
            ShowStudioWindow();
        }

        await _coordinator.InitializeAsync();

        int capIdx = Array.FindIndex(e.Args, a => string.Equals(a, "--capture-verification", StringComparison.OrdinalIgnoreCase));
        if (capIdx >= 0 && capIdx + 1 < e.Args.Length)
        {
            await CaptureAllSurfacesForVerificationAsync(e.Args[capIdx + 1]);
            PerformCleanExit();
        }
    }

    private async Task CaptureAllSurfacesForVerificationAsync(string outDir)
    {
        Directory.CreateDirectory(outDir);
        if (_coordinator is null) return;

        ShowStudioWindow();
        await Task.Delay(500);

        if (_studioWindow is not null)
        {
            SaveElementPng(_studioWindow, Path.Combine(outDir, "studio_obsidian.png"));

            // Also capture Fès Alabaster light theme
            ThemePaletteManager.ApplyTheme(AppThemeKind.FesAlabaster);
            _studioWindow.RefreshDashboard();
            await Task.Delay(150);
            SaveElementPng(_studioWindow, Path.Combine(outDir, "studio_alabaster.png"));

            // Restore configured theme
            ThemePaletteManager.ApplyTheme(_coordinator.Settings.Theme);
            _studioWindow.RefreshDashboard();
            await Task.Delay(100);
        }

        if (_taskbarWidget is not null)
        {
            if (!_taskbarWidget.IsVisible) _taskbarWidget.Show();
            _taskbarWidget.RefreshDisplay();
            await Task.Delay(100);
            SaveElementPng(_taskbarWidget, Path.Combine(outDir, "taskbar_pill.png"));

            if (_flyoutWindow is not null)
            {
                _flyoutWindow.ShowAbovePill(new Rect(_taskbarWidget.Left, _taskbarWidget.Top, _taskbarWidget.Width, _taskbarWidget.Height));
                await Task.Delay(250);
                SaveElementPng(_flyoutWindow, Path.Combine(outDir, "taskbar_flyout.png"));
                _flyoutWindow.HideFlyout();
            }
        }

        if (_desktopWidget is not null)
        {
            if (!_desktopWidget.IsVisible) _desktopWidget.Show();
            _desktopWidget.RefreshWidget();
            await Task.Delay(100);
            SaveElementPng(_desktopWidget, Path.Combine(outDir, "desktop_widget.png"));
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

    private static void SaveElementPng(Window window, string filePath)
    {
        window.UpdateLayout();
        int w = Math.Max(1, (int)Math.Ceiling(window.ActualWidth));
        int h = Math.Max(1, (int)Math.Ceiling(window.ActualHeight));
        var rtb = new RenderTargetBitmap(w, h, 96, 96, PixelFormats.Pbgra32);
        rtb.Render(window);
        var enc = new PngBitmapEncoder();
        enc.Frames.Add(BitmapFrame.Create(rtb));
        using var fs = File.Create(filePath);
        enc.Save(fs);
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

        _studioWindow.Activate();
        _coordinator.SetInteractiveSurfaceVisible(true);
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

    private void SyncTaskbarWidgetVisibility()
    {
        if (_coordinator is null || _taskbarWidget is null) return;
        if (_coordinator.Settings.TaskbarWidgetEnabled)
        {
            if (!_taskbarWidget.IsVisible) _taskbarWidget.Show();
            _taskbarWidget.RefreshDisplay();
        }
        else
        {
            _taskbarWidget.Hide();
        }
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
        _flyoutWindow?.Close();
        _taskbarWidget?.Close();
        _desktopWidget?.Close();
        _studioWindow?.ForceClose();
        _coordinator?.Dispose();
        _singleInstanceMutex?.ReleaseMutex();
        _singleInstanceMutex?.Dispose();
        Shutdown(0);
    }
}
