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
use windows::Win32::UI::Shell::{ABM_GETTASKBARPOS, APPBARDATA};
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

#[derive(Clone, Copy, Debug)]
pub struct Taskbar {
    pub rect: RECT,
    /// Left edge of the notification area, or a sensible guess.
    pub notify_left: i32,
    pub horizontal: bool,
    pub at_bottom: bool,
    pub dpi: u32,
}

pub fn taskbar_forced() -> Option<Taskbar> { taskbar_impl(true) }
pub fn taskbar() -> Option<Taskbar> { taskbar_impl(false) }

fn taskbar_impl(force_scan: bool) -> Option<Taskbar> {
    unsafe {
        let tray = FindWindowW(w!("Shell_TrayWnd"), PCWSTR::null()).ok()?;
        let mut rect = RECT::default();
        GetWindowRect(tray, &mut rect).ok()?;
        let (w_, h_) = (rect.right - rect.left, rect.bottom - rect.top);
        let horizontal = w_ >= h_;

        let mut abd = APPBARDATA { cbSize: std::mem::size_of::<APPBARDATA>() as u32, ..Default::default() };
        let mut at_bottom = true;
        if SHAppBarMessage(ABM_GETTASKBARPOS, &mut abd) != 0 {
            at_bottom = abd.uEdge == 3; // ABE_BOTTOM
        } else {
            at_bottom = rect.top > 100;
        }

        let dpi = dpi_for(tray) as f32 / 96.0;
        let mut notify_left = rect.right - (210.0 * dpi) as i32;
        if let Ok(notify) = FindWindowExW(Some(tray), None, w!("TrayNotifyWnd"), PCWSTR::null()) {
            let mut nr = RECT::default();
            if GetWindowRect(notify, &mut nr).is_ok() && nr.left > rect.left + 200 {
                notify_left = nr.left;
            }
        }
        // Windows 11 draws the weather / Widgets button left of the tray inside its XAML surface.
        if let Some(wl) = crate::uia::widgets_left(tray, rect, force_scan) {
            if wl < notify_left { notify_left = wl; }
        }
        Some(Taskbar { rect, notify_left, horizontal, at_bottom, dpi: dpi_for(tray) })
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
        let agent = wide("3ibada/2.2 (+https://github.com/Bosaj/3ibada)");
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
                    let ok = WinHttpSendRequest(req, None, None, 0, 0, 0).is_ok() && WinHttpReceiveResponse(req, std::ptr::null_mut()).is_ok();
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
