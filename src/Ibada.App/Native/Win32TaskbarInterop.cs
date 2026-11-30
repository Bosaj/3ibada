using System.Diagnostics;
using System.Runtime.InteropServices;
using System.Windows;
using System.Windows.Interop;
using System.Windows.Media;

namespace Ibada.App.Native;

public static class Win32TaskbarInterop
{
    private const int GWL_EXSTYLE = -20;
    private const int WS_EX_TOOLWINDOW = 0x00000080;
    private const int WS_EX_NOACTIVATE = 0x08000000;
    private const int WS_EX_TRANSPARENT = 0x00000020;

    private static readonly IntPtr HWND_TOPMOST = new(-1);
    private const uint SWP_NOMOVE = 0x0002;
    private const uint SWP_NOSIZE = 0x0001;
    private const uint SWP_NOACTIVATE = 0x0010;
    private const uint SWP_SHOWWINDOW = 0x0040;

    private const uint ABM_GETTASKBARPOS = 0x00000005;
    private const uint MONITOR_DEFAULTTONEAREST = 0x00000002;

    [StructLayout(LayoutKind.Sequential)]
    public struct RECT
    {
        public int Left;
        public int Top;
        public int Right;
        public int Bottom;

        public int Width => Right - Left;
        public int Height => Bottom - Top;
    }

    [StructLayout(LayoutKind.Sequential)]
    private struct APPBARDATA
    {
        public int cbSize;
        public IntPtr hWnd;
        public uint uCallbackMessage;
        public uint uEdge;
        public RECT rc;
        public IntPtr lParam;
    }

    [StructLayout(LayoutKind.Sequential)]
    private struct MONITORINFO
    {
        public int cbSize;
        public RECT rcMonitor;
        public RECT rcWork;
        public uint dwFlags;
    }

    [DllImport("user32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    private static extern IntPtr FindWindow(string? lpClassName, string? lpWindowName);

    [DllImport("user32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    private static extern IntPtr FindWindowEx(IntPtr hwndParent, IntPtr hwndChildAfter, string? lpszClass, string? lpszWindow);

    [DllImport("user32.dll")]
    [return: MarshalAs(UnmanagedType.Bool)]
    private static extern bool GetWindowRect(IntPtr hWnd, out RECT lpRect);

    [DllImport("user32.dll")]
    private static extern uint GetDpiForWindow(IntPtr hwnd);

    [DllImport("user32.dll", EntryPoint = "GetWindowLongPtrW")]
    private static extern IntPtr GetWindowLongPtr64(IntPtr hWnd, int nIndex);

    [DllImport("user32.dll", EntryPoint = "SetWindowLongPtrW")]
    private static extern IntPtr SetWindowLongPtr64(IntPtr hWnd, int nIndex, IntPtr dwNewLong);

    [DllImport("user32.dll")]
    [return: MarshalAs(UnmanagedType.Bool)]
    private static extern bool SetWindowPos(IntPtr hWnd, IntPtr hWndInsertAfter, int x, int y, int cx, int cy, uint uFlags);

    [DllImport("user32.dll")]
    private static extern IntPtr GetForegroundWindow();

    [DllImport("user32.dll")]
    private static extern IntPtr GetDesktopWindow();

    [DllImport("user32.dll")]
    private static extern IntPtr GetShellWindow();

    [DllImport("user32.dll")]
    private static extern IntPtr MonitorFromWindow(IntPtr hwnd, uint dwFlags);

    [DllImport("user32.dll")]
    [return: MarshalAs(UnmanagedType.Bool)]
    private static extern bool GetMonitorInfo(IntPtr hMonitor, ref MONITORINFO lpmi);

    [DllImport("shell32.dll")]
    private static extern IntPtr SHAppBarMessage(uint dwMessage, ref APPBARDATA pData);

    [DllImport("psapi.dll")]
    [return: MarshalAs(UnmanagedType.Bool)]
    private static extern bool EmptyWorkingSet(IntPtr hProcess);

    public static void ApplyToolWindowStyle(Window window, bool noActivate, bool clickThrough = false)
    {
        var hwnd = new WindowInteropHelper(window).Handle;
        if (hwnd == IntPtr.Zero) return;

        long exStyle = GetWindowLongPtr64(hwnd, GWL_EXSTYLE).ToInt64();
        exStyle |= WS_EX_TOOLWINDOW;

        if (noActivate)
            exStyle |= WS_EX_NOACTIVATE;
        else
            exStyle &= ~WS_EX_NOACTIVATE;

        if (clickThrough)
            exStyle |= WS_EX_TRANSPARENT;
        else
            exStyle &= ~WS_EX_TRANSPARENT;

        SetWindowLongPtr64(hwnd, GWL_EXSTYLE, new IntPtr(exStyle));
    }

    public static void AssertTopmostNoActivate(Window window)
    {
        var hwnd = new WindowInteropHelper(window).Handle;
        if (hwnd == IntPtr.Zero) return;
        SetWindowPos(hwnd, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW);
    }

    /// <summary>
    /// Computes the optimal DIP (WPF device-independent pixel) coordinates to dock a pill widget
    /// onto the Windows 11 taskbar just to the left of the system tray, using a resilient 3-tier resolver.
    /// </summary>
    public static (double LeftDip, double TopDip, double HeightDip) ComputeTaskbarPillSlot(
        Visual targetVisual,
        double pillWidthDip,
        int rightOffsetDip)
    {
        double dpiScale = 1.0;
        var source = PresentationSource.FromVisual(targetVisual);
        if (source?.CompositionTarget is not null)
        {
            dpiScale = source.CompositionTarget.TransformToDevice.M11;
        }

        // Tier 1: Direct Shell_TrayWnd + TrayNotifyWnd inspection
        IntPtr hwndTray = FindWindow("Shell_TrayWnd", null);
        if (hwndTray != IntPtr.Zero && GetWindowRect(hwndTray, out var trayRect) && trayRect.Width > 200 && trayRect.Height > 24)
        {
            uint winDpi = GetDpiForWindow(hwndTray);
            if (winDpi >= 96)
                dpiScale = winDpi / 96.0;

            double trayRightAnchorPx = trayRect.Right - (210.0 * dpiScale);
            IntPtr hwndNotify = FindWindowEx(hwndTray, IntPtr.Zero, "TrayNotifyWnd", null);
            if (hwndNotify != IntPtr.Zero && GetWindowRect(hwndNotify, out var notifyRect) && notifyRect.Left > trayRect.Left + 200)
            {
                trayRightAnchorPx = notifyRect.Left;
            }

            double barHeightDip = Math.Clamp(trayRect.Height / dpiScale, 36.0, 56.0);
            double pillHeightDip = Math.Min(38.0, barHeightDip - 6.0);
            double topDip = (trayRect.Top / dpiScale) + ((barHeightDip - pillHeightDip) / 2.0);
            double leftDip = (trayRightAnchorPx / dpiScale) - pillWidthDip - rightOffsetDip;

            return (Math.Max(12.0, leftDip), topDip, pillHeightDip);
        }

        // Tier 2: SHAppBarMessage
        var abd = new APPBARDATA { cbSize = Marshal.SizeOf<APPBARDATA>() };
        if (SHAppBarMessage(ABM_GETTASKBARPOS, ref abd) != IntPtr.Zero && abd.rc.Width > 200 && abd.rc.Height > 24)
        {
            double barHeightDip = Math.Clamp(abd.rc.Height / dpiScale, 36.0, 56.0);
            double pillHeightDip = Math.Min(38.0, barHeightDip - 6.0);
            double topDip = (abd.rc.Top / dpiScale) + ((barHeightDip - pillHeightDip) / 2.0);
            double leftDip = (abd.rc.Right / dpiScale) - 210.0 - pillWidthDip - rightOffsetDip;
            return (Math.Max(12.0, leftDip), topDip, pillHeightDip);
        }

        // Tier 3: SystemParameters PrimaryScreen vs WorkArea fallback
        double screenW = SystemParameters.PrimaryScreenWidth;
        double screenH = SystemParameters.PrimaryScreenHeight;
        var work = SystemParameters.WorkArea;
        double estBarHeight = screenH > work.Bottom + 20 ? (screenH - work.Bottom) : 48.0;
        double fallbackPillH = Math.Min(38.0, Math.Max(32.0, estBarHeight - 8.0));
        double fallbackTop = screenH - estBarHeight + ((estBarHeight - fallbackPillH) / 2.0);
        double fallbackLeft = screenW - 220.0 - pillWidthDip - rightOffsetDip;

        return (Math.Max(12.0, fallbackLeft), fallbackTop, fallbackPillH);
    }

    public static bool IsForegroundFullscreenApp(IntPtr ownTaskbarHwnd)
    {
        try
        {
            IntPtr fg = GetForegroundWindow();
            if (fg == IntPtr.Zero || fg == ownTaskbarHwnd || fg == GetDesktopWindow() || fg == GetShellWindow())
                return false;

            IntPtr tray = FindWindow("Shell_TrayWnd", null);
            if (fg == tray)
                return false;

            if (!GetWindowRect(fg, out var winRect))
                return false;

            IntPtr mon = MonitorFromWindow(fg, MONITOR_DEFAULTTONEAREST);
            if (mon == IntPtr.Zero)
                return false;

            var mi = new MONITORINFO { cbSize = Marshal.SizeOf<MONITORINFO>() };
            if (!GetMonitorInfo(mon, ref mi))
                return false;

            return winRect.Left <= mi.rcMonitor.Left &&
                   winRect.Top <= mi.rcMonitor.Top &&
                   winRect.Right >= mi.rcMonitor.Right &&
                   winRect.Bottom >= mi.rcMonitor.Bottom;
        }
        catch
        {
            return false;
        }
    }

    /// <summary>
    /// Gently trims unused working-set pages when Studio closes to background widget mode
    /// so RAM footprint stays minimal (~15-30 MB).
    /// </summary>
    public static void TrimBackgroundWorkingSet()
    {
        try
        {
            GC.Collect(1, GCCollectionMode.Optimized, blocking: false);
            using var proc = Process.GetCurrentProcess();
            EmptyWorkingSet(proc.Handle);
        }
        catch
        {
            // Ignore
        }
    }
}
