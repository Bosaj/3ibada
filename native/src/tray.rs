//! Notification-area icon, drawn at run time (no .ico file) and used for balloons.
use crate::win::wide;
use windows::Win32::Foundation::*;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;

pub const WM_TRAY: u32 = WM_APP + 1;
const ID: u32 = 1;

fn copy_wide<const N: usize>(dst: &mut [u16; N], s: &str) {
    let w: Vec<u16> = s.encode_utf16().take(N - 1).collect();
    dst[..w.len()].copy_from_slice(&w);
    dst[w.len()] = 0;
}

thread_local! { static ICON: std::cell::Cell<isize> = const { std::cell::Cell::new(0) }; }

/// The mishkat mark at the small-icon size, drawn once and reused.
pub fn star_icon() -> HICON {
    ICON.with(|c| {
        if c.get() == 0 {
            let size = unsafe { GetSystemMetrics(SM_CXSMICON) }.max(16) as usize;
            c.set(crate::logo::hicon(size).0 as isize);
        }
        HICON(c.get() as *mut _)
    })
}

fn base(hwnd: HWND) -> NOTIFYICONDATAW {
    NOTIFYICONDATAW { cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32, hWnd: hwnd, uID: ID, ..Default::default() }
}

pub fn add(hwnd: HWND, tip: &str) {
    let mut d = base(hwnd);
    d.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
    d.uCallbackMessage = WM_TRAY;
    d.hIcon = star_icon();
    copy_wide(&mut d.szTip, tip);
    unsafe { let _ = Shell_NotifyIconW(NIM_ADD, &d); }
}

pub fn set_tip(hwnd: HWND, tip: &str) {
    let mut d = base(hwnd);
    d.uFlags = NIF_TIP;
    copy_wide(&mut d.szTip, tip);
    unsafe { let _ = Shell_NotifyIconW(NIM_MODIFY, &d); }
}

pub fn balloon(hwnd: HWND, title: &str, msg: &str) {
    let mut d = base(hwnd);
    d.uFlags = NIF_INFO;
    copy_wide(&mut d.szInfoTitle, title);
    copy_wide(&mut d.szInfo, msg);
    d.dwInfoFlags = NIIF_INFO | NIIF_NOSOUND;
    unsafe { let _ = Shell_NotifyIconW(NIM_MODIFY, &d); }
}

pub fn remove(hwnd: HWND) {
    let d = base(hwnd);
    unsafe { let _ = Shell_NotifyIconW(NIM_DELETE, &d); }
}

/// Show a popup menu at the cursor and return the chosen command id (0 = none).
pub fn menu(hwnd: HWND, items: &[(u32, String, bool)]) -> u32 {
    unsafe {
        let Ok(m) = CreatePopupMenu() else { return 0 };
        for (id, label, checked) in items {
            if label.is_empty() {
                let _ = AppendMenuW(m, MF_SEPARATOR, 0, windows::core::PCWSTR::null());
            } else {
                let w = wide(label);
                let flags = if *checked { MF_STRING | MF_CHECKED } else { MF_STRING };
                let _ = AppendMenuW(m, flags, *id as usize, windows::core::PCWSTR(w.as_ptr()));
            }
        }
        let mut pt = POINT::default();
        let _ = GetCursorPos(&mut pt);
        let _ = SetForegroundWindow(hwnd);
        let cmd = TrackPopupMenu(m, TPM_RETURNCMD | TPM_RIGHTBUTTON | TPM_BOTTOMALIGN, pt.x, pt.y, Some(0), hwnd, None);
        let _ = PostMessageW(Some(hwnd), WM_NULL, WPARAM(0), LPARAM(0));
        let _ = DestroyMenu(m);
        cmd.0 as u32
    }
}
