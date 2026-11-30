//! Notification-area icon, drawn at run time (no .ico file) and used for balloons.
use crate::win::wide;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;

pub const WM_TRAY: u32 = WM_APP + 1;
const ID: u32 = 1;

fn copy_wide<const N: usize>(dst: &mut [u16; N], s: &str) {
    let w: Vec<u16> = s.encode_utf16().take(N - 1).collect();
    dst[..w.len()].copy_from_slice(&w);
    dst[w.len()] = 0;
}

/// 32x32 eight-pointed star, 4x4 supersampled, premultiplied BGRA.
pub fn star_icon() -> HICON {
    const N: usize = 32;
    let mut px = vec![0u32; N * N];
    let c = (N as f32) / 2.0;
    let poly: Vec<(f32, f32)> = (0..16)
        .map(|i| {
            let a = i as f32 * std::f32::consts::PI / 8.0 - std::f32::consts::FRAC_PI_2;
            let r = if i % 2 == 0 { 15.0 } else { 10.8 };
            (c + r * a.cos(), c + r * a.sin())
        })
        .collect();
    let inside = |x: f32, y: f32| {
        let mut hit = false;
        let mut j = poly.len() - 1;
        for i in 0..poly.len() {
            let (xi, yi) = poly[i];
            let (xj, yj) = poly[j];
            if (yi > y) != (yj > y) && x < (xj - xi) * (y - yi) / (yj - yi) + xi { hit = !hit; }
            j = i;
        }
        hit
    };
    for y in 0..N {
        for x in 0..N {
            let mut cover = 0;
            for sy in 0..4 { for sx in 0..4 {
                if inside(x as f32 + (sx as f32 + 0.5) / 4.0, y as f32 + (sy as f32 + 0.5) / 4.0) { cover += 1; }
            } }
            if cover == 0 { continue; }
            let a = (cover * 255 / 16) as u32;
            let d = ((x as f32 + 0.5 - c).powi(2) + (y as f32 + 0.5 - c).powi(2)).sqrt();
            let (r, g, b) = if d < 4.5 { (0xF2u32, 0xEEu32, 0xE6u32) } else { (0x3Du32, 0x4Au32, 0xE0u32) };
            px[y * N + x] = (a << 24) | ((r * a / 255) << 16) | ((g * a / 255) << 8) | (b * a / 255);
        }
    }
    unsafe {
        let color = CreateBitmap(N as i32, N as i32, 1, 32, Some(px.as_ptr() as *const _));
        let mask = CreateBitmap(N as i32, N as i32, 1, 1, None);
        let info = ICONINFO { fIcon: true.into(), xHotspot: 0, yHotspot: 0, hbmMask: mask, hbmColor: color };
        let icon = CreateIconIndirect(&info).unwrap_or_default();
        let _ = DeleteObject(color.into());
        let _ = DeleteObject(mask.into());
        icon
    }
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
