//! Thin Win32 helpers. Everything newer than Windows 8 is resolved at run time,
//! so one binary adapts to Windows 8.1, 10 and 11 instead of refusing to start.
use crate::time::{Date, Now};
use windows::core::{w, PCSTR, PCWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::DwmSetWindowAttribute;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress, LoadLibraryW};
use windows::Win32::System::ProcessStatus::EmptyWorkingSet;
use windows::Win32::System::Registry::*;
use windows::Win32::System::SystemInformation::*;
use windows::Win32::System::Threading::GetCurrentProcess;
use windows::Win32::UI::Shell::SHAppBarMessage;
use windows::Win32::UI::Shell::{ABM_GETSTATE, ABM_GETTASKBARPOS, APPBARDATA};
use windows::Win32::UI::WindowsAndMessaging::*;

pub fn wide(s: &str) -> Vec<u16> { s.encode_utf16().chain(std::iter::once(0)).collect() }

pub fn hinstance() -> HINSTANCE { unsafe { GetModuleHandleW(None).map(|m| HINSTANCE(m.0)).unwrap_or_default() } }

// ---- time -------------------------------------------------------------------------------

pub fn local_now() -> Now {
    let st = unsafe { GetLocalTime() };
    Now {
        date: Date::new(st.wYear as i32, st.wMonth as u8, st.wDay as u8),
        secs: st.wHour as u32 * 3600 + st.wMinute as u32 * 60 + st.wSecond as u32,
    }
}

/// Current UTC offset of this PC in minutes (daylight saving included).
pub fn pc_utc_offset_min() -> Option<i32> {
    let mut tz = windows::Win32::System::Time::TIME_ZONE_INFORMATION::default();
    let r = unsafe { windows::Win32::System::Time::GetTimeZoneInformation(&mut tz) };
    let extra = match r {
        2 => tz.DaylightBias, // TIME_ZONE_ID_DAYLIGHT
        _ => tz.StandardBias,
    };
    Some(-(tz.Bias + extra))
}

pub fn local_millis() -> u32 { unsafe { GetLocalTime().wMilliseconds as u32 } }

// ---- dpi --------------------------------------------------------------------------------

type GetDpiForWindowFn = unsafe extern "system" fn(HWND) -> u32;

pub fn dpi_for(hwnd: HWND) -> u32 {
    unsafe {
        if let Ok(user32) = LoadLibraryW(w!("user32.dll")) {
            if let Some(f) = GetProcAddress(user32, PCSTR(b"GetDpiForWindow\0".as_ptr())) {
                let f: GetDpiForWindowFn = std::mem::transmute(f);
                let d = f(hwnd);
                if d >= 96 { return d; }
            }
        }
        let dc = GetDC(None);
        let d = GetDeviceCaps(Some(dc), LOGPIXELSX);
        ReleaseDC(None, dc);
        if d >= 96 { d as u32 } else { 96 }
    }
}

// ---- system theme -----------------------------------------------------------------------

pub fn taskbar_prefers_dark() -> bool { reg_light_flag("SystemUsesLightTheme") }

pub fn system_prefers_dark() -> bool { reg_light_flag("AppsUseLightTheme") }

fn reg_light_flag(name: &str) -> bool {
    unsafe {
        let mut key = HKEY::default();
        if RegOpenKeyExW(HKEY_CURRENT_USER, w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"), None, KEY_READ, &mut key).is_err() {
            return false;
        }
        let mut data = 1u32;
        let mut size = 4u32;
        let nm = wide(name);
        let r = RegQueryValueExW(key, PCWSTR(nm.as_ptr()), None, None, Some(&mut data as *mut u32 as *mut u8), Some(&mut size));
        let _ = RegCloseKey(key);
        r.is_ok() && data == 0
    }
}

// ---- autostart --------------------------------------------------------------------------

pub fn set_autostart(on: bool) {
    if crate::package::is_packaged() { crate::package::set_startup_task(on); return; }
    unsafe {
        let mut key = HKEY::default();
        if RegCreateKeyExW(HKEY_CURRENT_USER, w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run"), None, PCWSTR::null(), REG_OPTION_NON_VOLATILE, KEY_WRITE, None, &mut key, None).is_err() {
            return;
        }
        if on {
            if let Ok(exe) = std::env::current_exe() {
                let cmd = wide(&format!("\"{}\" --background", exe.display()));
                let bytes = std::slice::from_raw_parts(cmd.as_ptr() as *const u8, cmd.len() * 2);
                let _ = RegSetValueExW(key, w!("3ibada"), None, REG_SZ, Some(bytes));
            }
        } else {
            let _ = RegDeleteValueW(key, w!("3ibada"));
        }
        let _ = RegCloseKey(key);
    }
}

/// When the exe was moved after "Start with Windows" was turned on, the Run entry points
/// at a file that is gone: point it at the running exe. A live entry is left alone.
pub fn repair_autostart() {
    if crate::package::is_packaged() { return; }
    unsafe {
        let mut buf = [0u16; 1024];
        let mut size = (buf.len() * 2) as u32;
        let r = RegGetValueW(HKEY_CURRENT_USER, w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run"), w!("3ibada"), RRF_RT_REG_SZ, None, Some(buf.as_mut_ptr() as *mut _), Some(&mut size));
        if r.is_err() { return; }
        let n = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        let cmd = String::from_utf16_lossy(&buf[..n]);
        let target = cmd.trim().trim_start_matches('"').split('"').next().unwrap_or("").to_string();
        if !target.is_empty() && !std::path::Path::new(&target).exists() { set_autostart(true); }
    }
}

// ---- memory -----------------------------------------------------------------------------

/// Hand unused pages back to the OS; keeps the resident footprint small while idle.
pub fn trim_memory() { unsafe { let _ = EmptyWorkingSet(GetCurrentProcess()); } }

// ---- window chrome ----------------------------------------------------------------------

pub fn round_corners(hwnd: HWND) {
    // DWMWA_WINDOW_CORNER_PREFERENCE = 33, DWMWCP_ROUND = 2. Ignored on builds that do not know it.
    let v: i32 = 2;
    unsafe { let _ = DwmSetWindowAttribute(hwnd, windows::Win32::Graphics::Dwm::DWMWINDOWATTRIBUTE(33), &v as *const i32 as *const _, 4); }
}

pub fn dark_title_bar(hwnd: HWND, dark: bool) {
    let v: i32 = dark as i32;
    unsafe { let _ = DwmSetWindowAttribute(hwnd, windows::Win32::Graphics::Dwm::DWMWINDOWATTRIBUTE(20), &v as *const i32 as *const _, 4); }
}

// ---- taskbar geometry -------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct Taskbar {
    pub rect: RECT,
    /// The notification area (clock and tray icons), or a sensible guess.
    pub tray: RECT,
    /// Edge of the clock cluster facing the rest of the bar: the tray, widened by the
    /// weather button when it sits next to the tray.
    pub clock_edge: i32,
    /// The far end of the bar from the clock.
    pub start_edge: i32,
    /// Spans taken by taskbar buttons (x for a horizontal bar, y for a vertical one).
    pub busy: Vec<(i32, i32)>,
    pub horizontal: bool,
    pub at_bottom: bool,
    /// Auto-hide is on.
    pub autohide: bool,
    /// Auto-hide has slid the bar off the screen.
    pub hidden: bool,
    pub dpi: u32,
}

pub fn taskbar() -> Option<Taskbar> { taskbar_impl(false) }
/// Like taskbar(), with a fresh look at the buttons (they move when apps open or close).
pub fn taskbar_rescan() -> Option<Taskbar> { taskbar_impl(true) }

fn taskbar_impl(force_scan: bool) -> Option<Taskbar> {
    unsafe {
        let tray_wnd = FindWindowW(w!("Shell_TrayWnd"), PCWSTR::null()).ok()?;
        let mut rect = RECT::default();
        GetWindowRect(tray_wnd, &mut rect).ok()?;
        let (w_, h_) = (rect.right - rect.left, rect.bottom - rect.top);
        let horizontal = w_ >= h_;

        let mut abd = APPBARDATA { cbSize: std::mem::size_of::<APPBARDATA>() as u32, hWnd: tray_wnd, ..Default::default() };
        let at_bottom = if SHAppBarMessage(ABM_GETTASKBARPOS, &mut abd) != 0 { abd.uEdge == 3 } else { rect.top > 100 }; // ABE_BOTTOM
        let autohide = SHAppBarMessage(ABM_GETSTATE, &mut abd) & 1 != 0; // ABS_AUTOHIDE

        // Auto-hide leaves a sliver of the bar on screen.
        let mut hidden = false;
        if autohide {
            let mon = MonitorFromWindow(tray_wnd, MONITOR_DEFAULTTONEAREST);
            let mut mi = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
            if GetMonitorInfoW(mon, &mut mi).as_bool() {
                let m = mi.rcMonitor;
                let vis_w = rect.right.min(m.right) - rect.left.max(m.left);
                let vis_h = rect.bottom.min(m.bottom) - rect.top.max(m.top);
                hidden = if horizontal { vis_h < h_ / 2 } else { vis_w < w_ / 2 };
            }
        }

        let dpi = dpi_for(tray_wnd);
        let k = dpi as f32 / 96.0;
        let mut tray = if horizontal {
            RECT { left: rect.right - (210.0 * k) as i32, ..rect }
        } else {
            RECT { top: rect.bottom - (120.0 * k) as i32, ..rect }
        };
        if let Ok(notify) = FindWindowExW(Some(tray_wnd), None, w!("TrayNotifyWnd"), PCWSTR::null()) {
            let mut nr = RECT::default();
            if GetWindowRect(notify, &mut nr).is_ok() && nr.right > nr.left && nr.bottom > nr.top { tray = nr; }
        }

        let scan = crate::uia::bar(tray_wnd, rect, force_scan);
        let (clock_edge, start_edge) = if horizontal {
            // Right-to-left Windows puts the clock on the left.
            let mirrored = (tray.left + tray.right) / 2 < (rect.left + rect.right) / 2;
            let mut edge = if mirrored { tray.right } else { tray.left };
            // The weather button joins the clock cluster when it sits on the clock's half.
            if let Some(wr) = scan.widgets {
                let mid = (rect.left + rect.right) / 2;
                if !mirrored && wr.left > mid { edge = edge.min(wr.left); }
                if mirrored && wr.right < mid { edge = edge.max(wr.right); }
            }
            (edge, if mirrored { rect.right } else { rect.left })
        } else {
            (tray.top, rect.top)
        };
        Some(Taskbar { rect, tray, clock_edge, start_edge, busy: scan.busy, horizontal, at_bottom, autohide, hidden, dpi })
    }
}

pub fn work_area() -> RECT {
    let mut r = RECT::default();
    unsafe { let _ = SystemParametersInfoW(SPI_GETWORKAREA, 0, Some(&mut r as *mut _ as *mut _), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0)); }
    r
}

/// Windows' "Animation effects" switch (Settings > Accessibility > Visual effects).
/// Read once a second at most: it is asked on every animated frame.
pub fn animations_enabled() -> bool {
    thread_local! { static CACHE: std::cell::Cell<(u64, bool)> = const { std::cell::Cell::new((0, true)) }; }
    let now = unsafe { windows::Win32::System::SystemInformation::GetTickCount64() };
    CACHE.with(|c| {
        let (at, v) = c.get();
        if at != 0 && now - at < 1000 { return v; }
        let mut on = windows::core::BOOL(1);
        unsafe { let _ = SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, Some(&mut on as *mut _ as *mut _), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0)); }
        let v = on.as_bool();
        c.set((now, v));
        v
    })
}

/// True when a foreground window covers its whole monitor (game, video, presentation).
pub fn foreground_is_fullscreen(ignore: &[HWND]) -> bool {
    unsafe {
        let fg = GetForegroundWindow();
        if fg.0.is_null() || ignore.contains(&fg) || fg == GetDesktopWindow() || fg == GetShellWindow() { return false; }
        // Shell surfaces cover the whole screen but are not full-screen apps: the desktop
        // (WorkerW, Progman), Start, search, Task View and Alt+Tab. Treating them as
        // full screen hid the pill whenever the user clicked the desktop.
        let mut cls = [0u16; 64];
        let n = GetClassNameW(fg, &mut cls) as usize;
        let class = String::from_utf16_lossy(&cls[..n]);
        const SHELL: [&str; 10] = ["Shell_TrayWnd", "Shell_SecondaryTrayWnd", "WorkerW", "Progman", "Windows.UI.Core.CoreWindow",
            "XamlExplorerHostIslandWindow", "MultitaskingViewFrame", "TaskSwitcherWnd", "ForegroundStaging", "NotifyIconOverflowWindow"];
        if SHELL.contains(&class.as_str()) { return false; }
        let mut r = RECT::default();
        if GetWindowRect(fg, &mut r).is_err() { return false; }
        let mon = MonitorFromWindow(fg, MONITOR_DEFAULTTONEAREST);
        // Only a full-screen app on the taskbar's own monitor hides the pill.
        if let Ok(tray) = FindWindowW(w!("Shell_TrayWnd"), PCWSTR::null()) {
            if MonitorFromWindow(tray, MONITOR_DEFAULTTONEAREST) != mon { return false; }
        }
        let mut mi = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
        if !GetMonitorInfoW(mon, &mut mi).as_bool() { return false; }
        r.left <= mi.rcMonitor.left && r.top <= mi.rcMonitor.top && r.right >= mi.rcMonitor.right && r.bottom >= mi.rcMonitor.bottom
    }
}

pub fn loword(l: isize) -> i32 { (l & 0xFFFF) as i16 as i32 }
pub fn hiword(l: isize) -> i32 { ((l >> 16) & 0xFFFF) as i16 as i32 }

// ---- http -------------------------------------------------------------------------------

/// Blocking HTTPS GET through WinHTTP (no extra TLS stack in the binary).
pub fn http_get(url: &str) -> Option<String> { http_bytes(url).map(|b| String::from_utf8_lossy(&b).into_owned()) }

/// Blocking HTTPS GET returning the raw body.
pub fn http_bytes(url: &str) -> Option<Vec<u8>> {
    use windows::Win32::Networking::WinHttp::*;
    unsafe {
        let agent = wide(concat!("3ibada/", env!("CARGO_PKG_VERSION"), " (+https://github.com/Bosaj/3ibada)"));
        let session = WinHttpOpen(PCWSTR(agent.as_ptr()), WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, PCWSTR::null(), PCWSTR::null(), 0);
        if session.is_null() { return None; }
        // Older Windows only enables TLS 1.0 by default; ask for 1.2.
        let protocols: u32 = 0x0000_0800;
        let _ = WinHttpSetOption(Some(session), WINHTTP_OPTION_SECURE_PROTOCOLS, Some(std::slice::from_raw_parts(&protocols as *const u32 as *const u8, 4)));
        let _ = WinHttpSetTimeouts(session, 8000, 8000, 10000, 15000);

        let mut comps = URL_COMPONENTS { dwStructSize: std::mem::size_of::<URL_COMPONENTS>() as u32, ..Default::default() };
        let (mut host, mut path) = ([0u16; 256], [0u16; 2048]);
        comps.lpszHostName = windows::core::PWSTR(host.as_mut_ptr());
        comps.dwHostNameLength = host.len() as u32;
        comps.lpszUrlPath = windows::core::PWSTR(path.as_mut_ptr());
        comps.dwUrlPathLength = path.len() as u32;
        let url_w = wide(url);
        let mut result = None;
        if WinHttpCrackUrl(&url_w[..url_w.len() - 1], 0, &mut comps).is_ok() {
            let conn = WinHttpConnect(session, PCWSTR(host.as_ptr()), comps.nPort, 0);
            if !conn.is_null() {
                let secure = comps.nScheme == WINHTTP_INTERNET_SCHEME_HTTPS;
                let req = WinHttpOpenRequest(conn, w!("GET"), PCWSTR(path.as_ptr()), PCWSTR::null(), PCWSTR::null(), std::ptr::null(), if secure { WINHTTP_FLAG_SECURE } else { WINHTTP_OPEN_REQUEST_FLAGS(0) });
                if !req.is_null() {
                    // habous.gov.ma answers 403 to a request without an Accept header.
                    let headers = wide("Accept: */*\r\n");
                    let ok = WinHttpSendRequest(req, Some(&headers[..headers.len() - 1]), None, 0, 0, 0).is_ok() && WinHttpReceiveResponse(req, std::ptr::null_mut()).is_ok();
                    if ok {
                        let mut status = 0u32;
                        let mut size = 4u32;
                        let _ = WinHttpQueryHeaders(req, WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER, PCWSTR::null(), Some(&mut status as *mut u32 as *mut _), &mut size, std::ptr::null_mut());
                        if status == 200 {
                            let mut body: Vec<u8> = Vec::new();
                            loop {
                                let mut avail = 0u32;
                                if WinHttpQueryDataAvailable(req, &mut avail).is_err() || avail == 0 { break; }
                                let mut buf = vec![0u8; avail as usize];
                                let mut read = 0u32;
                                if WinHttpReadData(req, buf.as_mut_ptr() as *mut _, avail, &mut read).is_err() || read == 0 { break; }
                                body.extend_from_slice(&buf[..read as usize]);
                                if body.len() > 16 * 1024 * 1024 { break; }
                            }
                            result = Some(body);
                        }
                    }
                    let _ = WinHttpCloseHandle(req);
                }
                let _ = WinHttpCloseHandle(conn);
            }
        }
        let _ = WinHttpCloseHandle(session);
        result
    }
}
