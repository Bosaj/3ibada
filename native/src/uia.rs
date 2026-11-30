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

thread_local! { static CACHE: std::cell::Cell<(u32, i32)> = const { std::cell::Cell::new((0, i32::MIN)) }; static UIA: RefCell<Option<IUIAutomation>> = const { RefCell::new(None) }; }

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

/// Left edge of the taskbar Widgets / weather button when it sits on the right half of
/// the bar (next to the tray). Cached for 20 s because a UIA walk is not free;
/// pass `force` after Explorer restarts or the display changes.
pub fn widgets_left(tray: HWND, bar: RECT, force: bool) -> Option<i32> {
    use windows::Win32::System::SystemInformation::GetTickCount;
    let now = unsafe { GetTickCount() };
    let (at, left) = CACHE.with(|c| c.get());
    if !force && at != 0 && now.wrapping_sub(at) < 20_000 {
        return if left == i32::MIN { None } else { Some(left) };
    }
    let mid = bar.left + (bar.right - bar.left) / 2;
    let found = scan(tray).into_iter()
        .filter(|e| e.id == "WidgetsButton" && e.r.left > mid)
        .map(|e| e.r.left)
        .min();
    CACHE.with(|c| c.set((now.max(1), found.unwrap_or(i32::MIN))));
    found
}
