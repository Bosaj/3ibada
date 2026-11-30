using Drawing = System.Drawing;
using Drawing2D = System.Drawing.Drawing2D;
using Forms = System.Windows.Forms;

namespace Ibada.App.Services;

public sealed class TrayIconService : IDisposable
{
    private readonly Forms.NotifyIcon _notifyIcon;
    private readonly Drawing.Icon _customIcon;

    public event Action? OpenStudioRequested;
    public event Action? ToggleTaskbarWidgetRequested;
    public event Action? ToggleDesktopWidgetRequested;
    public event Action? SyncLockScreenRequested;
    public event Action? ExitRequested;

    public TrayIconService()
    {
        _customIcon = CreateRubElHizbIcon();

        var menu = new Forms.ContextMenuStrip
        {
            BackColor = Drawing.Color.FromArgb(15, 20, 27),
            ForeColor = Drawing.Color.FromArgb(241, 245, 249),
            ShowImageMargin = false,
            Font = new Drawing.Font("Segoe UI", 9.5f, Drawing.FontStyle.Regular)
        };

        var openItem = new Forms.ToolStripMenuItem("۞  Open 3ibada Studio") { Font = new Drawing.Font("Segoe UI", 9.5f, Drawing.FontStyle.Bold) };
        openItem.Click += (_, _) => OpenStudioRequested?.Invoke();

        var taskbarItem = new Forms.ToolStripMenuItem("Toggle Taskbar Pill Widget");
        taskbarItem.Click += (_, _) => ToggleTaskbarWidgetRequested?.Invoke();

        var desktopItem = new Forms.ToolStripMenuItem("Toggle Desktop Floating Widget");
        desktopItem.Click += (_, _) => ToggleDesktopWidgetRequested?.Invoke();

        var lockItem = new Forms.ToolStripMenuItem("Sync Lock Screen Schedule Now");
        lockItem.Click += (_, _) => SyncLockScreenRequested?.Invoke();

        var exitItem = new Forms.ToolStripMenuItem("Quit 3ibada");
        exitItem.Click += (_, _) => ExitRequested?.Invoke();

        menu.Items.Add(openItem);
        menu.Items.Add(new Forms.ToolStripSeparator());
        menu.Items.Add(taskbarItem);
        menu.Items.Add(desktopItem);
        menu.Items.Add(lockItem);
        menu.Items.Add(new Forms.ToolStripSeparator());
        menu.Items.Add(exitItem);

        _notifyIcon = new Forms.NotifyIcon
        {
            Icon = _customIcon,
            Text = "3ibada — Salat Companion",
            Visible = true,
            ContextMenuStrip = menu
        };

        _notifyIcon.DoubleClick += (_, _) => OpenStudioRequested?.Invoke();
    }

    public void UpdateTooltip(string text)
    {
        if (string.IsNullOrWhiteSpace(text)) return;
        // NotifyIcon.Text max length on Windows is 127 chars
        _notifyIcon.Text = text.Length > 120 ? text[..120] : text;
    }

    public void ShowPrayerNotification(string title, string message)
    {
        try
        {
            _notifyIcon.ShowBalloonTip(7000, title, message, Forms.ToolTipIcon.None);
        }
        catch
        {
            // Ignore shell notification suppression
        }
    }

    [System.Runtime.InteropServices.DllImport("user32.dll", SetLastError = true)]
    private static extern bool DestroyIcon(IntPtr hIcon);

    private static Drawing.Icon CreateRubElHizbIcon()
    {
        using var bmp = new Drawing.Bitmap(32, 32);
        using (var g = Drawing.Graphics.FromImage(bmp))
        {
            g.SmoothingMode = Drawing2D.SmoothingMode.AntiAlias;
            g.Clear(Drawing.Color.Transparent);

            using var bgBrush = new Drawing.SolidBrush(Drawing.Color.FromArgb(245, 13, 19, 26));
            using var borderPen = new Drawing.Pen(Drawing.Color.FromArgb(220, 212, 168, 83), 1.8f);
            g.FillEllipse(bgBrush, 1, 1, 29, 29);
            g.DrawEllipse(borderPen, 1.5f, 1.5f, 28, 28);

            // Rub el Hizb 8-pointed Moroccan star (two overlapping rotated squares)
            using var starPen = new Drawing.Pen(Drawing.Color.FromArgb(255, 52, 211, 153), 1.8f);
            g.DrawRectangle(starPen, 9, 9, 14, 14);

            g.TranslateTransform(16, 16);
            g.RotateTransform(45);
            g.DrawRectangle(starPen, -7, -7, 14, 14);
            g.ResetTransform();

            using var centerBrush = new Drawing.SolidBrush(Drawing.Color.FromArgb(255, 212, 168, 83));
            g.FillEllipse(centerBrush, 13.5f, 13.5f, 5, 5);
        }

        IntPtr hIcon = bmp.GetHicon();
        try
        {
            using var temp = Drawing.Icon.FromHandle(hIcon);
            return (Drawing.Icon)temp.Clone();
        }
        finally
        {
            DestroyIcon(hIcon);
        }
    }

    public void Dispose()
    {
        _notifyIcon.Visible = false;
        _notifyIcon.Dispose();
        _customIcon.Dispose();
    }
}
