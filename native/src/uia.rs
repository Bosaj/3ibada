//! UI Automation scan of the Windows 11 taskbar. Explorer draws the weather / widgets
//! button inside its XAML surface, so it has no HWND of its own; UIA is the only way
//! to learn where it sits and keep the pill off it.
use std::cell::RefCell;
use windows::core::Interface;
use windows::Win32::Foundation::*;
use windows::Win32::System::Com::*;
use windows::Win32::UI::Accessibility::*;

#[derive(Clone, Debug)]
pub struct Elem { pub id: String, pub class: String, pub name: String, pub r: RECT }

thread_local! { static UIA: RefCell<Option<IUIAutomation>> = const { RefCell::new(None) }; }

pub fn init() {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let ua: Option<IUIAutomation> = CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER).ok();
        UIA.with(|u| *u.borrow_mut() = ua);
    }
}

pub fn scan(tray: HWND) -> Vec<Elem> {
    UIA.with(|u| {
        let u = u.borrow();
        let Some(ua) = u.as_ref() else { return Vec::new() };
        unsafe {
            let Ok(root) = ua.ElementFromHandle(tray) else { return Vec::new() };
            let Ok(cond) = ua.CreateTrueCondition() else { return Vec::new() };
            let Ok(arr) = root.FindAll(TreeScope_Descendants, &cond) else { return Vec::new() };
            let n = arr.Length().unwrap_or(0);
            let mut out = Vec::new();
            for i in 0..n {
                let Ok(e) = arr.GetElement(i) else { continue };
                let Ok(r) = e.CurrentBoundingRectangle() else { continue };
                if r.right <= r.left || r.bottom <= r.top { continue; }
                out.push(Elem {
                    id: e.CurrentAutomationId().map(|s| s.to_string()).unwrap_or_default(),
                    class: e.CurrentClassName().map(|s| s.to_string()).unwrap_or_default(),
                    name: e.CurrentName().map(|s| s.to_string()).unwrap_or_default(),
                    r,
                });
            }
            let _ = ua.cast::<IUIAutomation>();
            out
        }
    })
}

/// What sits on the taskbar besides the tray: the weather button and the spans taken
/// by buttons (Start, search, apps). Cached for 20 s because a UIA walk is not free;
/// `force` asks for a fresh walk, at most one a second.
#[derive(Clone, Default)]
pub struct BarScan { pub widgets: Option<RECT>, pub busy: Vec<(i32, i32)> }

thread_local! { static SCAN: RefCell<(u32, Option<BarScan>)> = const { RefCell::new((0, None)) }; }

pub fn bar(tray: HWND, bar: RECT, force: bool) -> BarScan {
    use windows::Win32::System::SystemInformation::GetTickCount;
    let now = unsafe { GetTickCount() };
    let fresh = SCAN.with(|c| {
        let c = c.borrow();
        let age = now.wrapping_sub(c.0);
        match &c.1 { Some(s) if age < if force { 1_000 } else { 20_000 } => Some(s.clone()), _ => None }
    });
    if let Some(s) = fresh { return s; }
    let (bw, bh) = (bar.right - bar.left, bar.bottom - bar.top);
    let mut out = BarScan::default();
    for e in scan(tray) {
        let r = e.r;
        let inside = r.left >= bar.left - 2 && r.right <= bar.right + 2 && r.top >= bar.top - 2 && r.bottom <= bar.bottom + 2;
        if !inside { continue; }
        if e.id == "WidgetsButton" { out.widgets = Some(r); }
        let (w, h) = (r.right - r.left, r.bottom - r.top);
        // Buttons are nearly as tall as the bar; containers span most of its width.
        let tall = if bw >= bh { h * 2 >= bh } else { w * 2 >= bw };
        let small = if bw >= bh { w * 2 <= bw } else { h * 2 <= bh };
        let skip = e.id == "TaskbarFrame" || e.class.contains("InputSite") || e.class.starts_with("SystemTray.") || e.class == "TrayNotifyWnd";
        if tall && small && !skip {
            out.busy.push(if bw >= bh { (r.left, r.right) } else { (r.top, r.bottom) });
        }
    }
    SCAN.with(|c| *c.borrow_mut() = (now.max(1), Some(out.clone())));
    out
}
