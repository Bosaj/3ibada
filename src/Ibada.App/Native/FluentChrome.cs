using System.Drawing;
using System.Drawing.Imaging;
using System.Runtime.InteropServices;
using System.Windows;
using System.Windows.Interop;
using Wpf.Ui.Controls;

namespace Ibada.App.Native;

public static class FluentChrome
{
    private const int DWMWA_WINDOW_CORNER_PREFERENCE = 33;
    private const int DWMWA_EXTENDED_FRAME_BOUNDS = 9;
    private const int DWMWCP_ROUND = 2;

    [DllImport("dwmapi.dll")]
    private static extern int DwmSetWindowAttribute(IntPtr hwnd, int attr, ref int value, int size);

    [DllImport("dwmapi.dll")]
    private static extern int DwmGetWindowAttribute(IntPtr hwnd, int attr, out Win32TaskbarInterop.RECT rect, int size);

    /// <summary>Applies the Windows 11 Acrylic/Mica material and rounded corners to a borderless window.</summary>
    public static void Apply(Window window, WindowBackdropType backdrop = WindowBackdropType.Acrylic)
    {
        var hwnd = new WindowInteropHelper(window).EnsureHandle();
        int round = DWMWCP_ROUND;
        DwmSetWindowAttribute(hwnd, DWMWA_WINDOW_CORNER_PREFERENCE, ref round, sizeof(int));
        try { WindowBackdrop.ApplyBackdrop(window, backdrop); } catch { /* older builds: keep solid card */ }
    }

    /// <summary>Copies the on-screen pixels of a window (includes Mica/Acrylic, which RenderTargetBitmap cannot see).</summary>
    public static bool CaptureWindow(Window window, string path, int padding = 0)
    {
        var hwnd = new WindowInteropHelper(window).Handle;
        if (hwnd == IntPtr.Zero) return false;
        if (DwmGetWindowAttribute(hwnd, DWMWA_EXTENDED_FRAME_BOUNDS, out var r, Marshal.SizeOf<Win32TaskbarInterop.RECT>()) != 0)
            return false;
        return CaptureRect(r.Left - padding, r.Top - padding, r.Width + padding * 2, r.Height + padding * 2, path);
    }

    public static bool CaptureRect(int x, int y, int w, int h, string path)
    {
        if (w <= 0 || h <= 0) return false;
        using var bmp = new Bitmap(w, h, PixelFormat.Format32bppArgb);
        using (var g = Graphics.FromImage(bmp))
            g.CopyFromScreen(x, y, 0, 0, new System.Drawing.Size(w, h));
        bmp.Save(path, ImageFormat.Png);
        return true;
    }

    public static bool CaptureTaskbarStrip(string path)
    {
        var tray = FindWindow("Shell_TrayWnd", null);
        if (tray == IntPtr.Zero || !GetWindowRect(tray, out var r)) return false;
        return CaptureRect(r.Left, r.Top, r.Width, r.Height, path);
    }

    public static bool TryGetNativeBounds(Window window, out Rect dipBounds)
    {
        dipBounds = Rect.Empty;
        var hwnd = new WindowInteropHelper(window).Handle;
        if (hwnd == IntPtr.Zero || !GetWindowRect(hwnd, out var r)) return false;

        double scale = 1.0;
        var src = PresentationSource.FromVisual(window);
        if (src?.CompositionTarget is not null) scale = src.CompositionTarget.TransformToDevice.M11;
        dipBounds = new Rect(r.Left / scale, r.Top / scale, r.Width / scale, r.Height / scale);
        return true;
    }

    [DllImport("user32.dll", CharSet = CharSet.Unicode)]
    private static extern IntPtr FindWindow(string? cls, string? name);

    [DllImport("user32.dll")]
    [return: MarshalAs(UnmanagedType.Bool)]
    private static extern bool GetWindowRect(IntPtr h, out Win32TaskbarInterop.RECT r);
}
