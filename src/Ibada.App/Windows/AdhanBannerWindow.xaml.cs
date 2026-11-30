using System.Windows;
using System.Windows.Threading;
using Ibada.App.Native;
using Ibada.App.Services;

namespace Ibada.App.Windows;

public partial class AdhanBannerWindow : Window
{
    private readonly AppCoordinator _coordinator;
    private readonly DispatcherTimer _autoCloseTimer;

    public AdhanBannerWindow(AppCoordinator coordinator, string title, string body)
    {
        InitializeComponent();
        _coordinator = coordinator;
        BannerTitleText.Text = title;
        BannerBodyText.Text = body;

        SourceInitialized += (_, _) =>
        {
            Win32TaskbarInterop.ApplyToolWindowStyle(this, noActivate: true);
            FluentChrome.Apply(this, Wpf.Ui.Controls.WindowBackdropType.Acrylic);
        };
        Loaded += (_, _) =>
        {
            var work = SystemParameters.WorkArea;
            Left = work.Right - ActualWidth - 18;
            Top = work.Top + 18;
        };

        _autoCloseTimer = new DispatcherTimer { Interval = TimeSpan.FromSeconds(14) };
        _autoCloseTimer.Tick += (_, _) =>
        {
            _autoCloseTimer.Stop();
            Close();
        };
        _autoCloseTimer.Start();
    }

    private void OnDismissClick(object sender, RoutedEventArgs e)
    {
        _autoCloseTimer.Stop();
        _coordinator.AlertService.StopSound();
        Close();
    }
}
