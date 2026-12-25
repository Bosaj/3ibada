//! Windows, message loop and user actions.
use crate::app::*;
use crate::gfx::{Canvas, Layered, Surface};
use crate::model::*;
use crate::{catalog, i18n, lockscreen, schedule, sound, studio, tray, views, win};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::RemoteDesktop::WTSRegisterSessionNotification;
use windows::Win32::System::SystemInformation::GetTickCount;
use windows::Win32::UI::Accessibility::{SetWinEventHook, HWINEVENTHOOK};
use windows::Win32::UI::Controls::Dialogs::*;
use windows::Win32::UI::Controls::WM_MOUSELEAVE;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;

#[derive(Clone, Copy, Default)]
pub struct Hwnds { pub core: HWND, pub pill: HWND, pub flyout: HWND, pub widget: HWND, pub banner: HWND, pub studio: HWND, pub edit: HWND }

thread_local! {
    static HW: Cell<Hwnds> = Cell::new(Hwnds::default());
    static SURF: RefCell<HashMap<isize, Surface>> = RefCell::new(HashMap::new());
    static DRAG: Cell<Option<(i32, i32)>> = const { Cell::new(None) };
    static LAST_FLYOUT_HIDE: Cell<u32> = const { Cell::new(0) };
    static EDIT_BRUSH: Cell<(u32, isize)> = const { Cell::new((0, 0)) };
    static TASKBAR_CREATED: Cell<u32> = const { Cell::new(0) };
    /// The taskbar pill draws with per-pixel alpha so the taskbar shows through it.
    static PILL: RefCell<Option<Layered>> = const { RefCell::new(None) };
    static PILL_HOT: Cell<bool> = const { Cell::new(false) };
    /// Which pill layout is drawn: a level from views::pill_size, or views::PILL_VERTICAL.
    static PILL_LEVEL: Cell<usize> = const { Cell::new(0) };
    /// Where the pill sits: distance from the clock edge in pixels, and whether the
    /// clock is on the left (right-to-left Windows). Shift-drag starts from here.
    static PILL_SPOT: Cell<(i32, bool)> = const { Cell::new((0, false)) };
    static AUTOHIDDEN: Cell<bool> = const { Cell::new(false) };
}

pub fn hw() -> Hwnds { HW.with(|h| h.get()) }
fn set_hw(f: impl FnOnce(&mut Hwnds)) { HW.with(|h| { let mut v = h.get(); f(&mut v); h.set(v); }) }
fn live(h: HWND) -> bool { !h.0.is_null() && unsafe { IsWindow(Some(h)).as_bool() } }
fn shown(h: HWND) -> bool { live(h) && unsafe { IsWindowVisible(h).as_bool() } }
fn colorref(rgb: u32) -> COLORREF { COLORREF(((rgb & 0xFF) << 16) | (rgb & 0xFF00) | ((rgb >> 16) & 0xFF)) }
fn px(dip: f32, dpi: u32) -> i32 { (dip * dpi as f32 / 96.0).round() as i32 }
fn lang_now() -> Lang { with(|a| a.s.lang).unwrap_or(Lang::En) }

pub fn redraw_all() {
    let h = hw();
    for w in [h.flyout, h.widget, h.banner, h.studio] {
        if shown(w) { unsafe { let _ = InvalidateRect(Some(w), None, false); } }
    }
    render_pill();
}

/// Draw the pill into its layered window. Layered windows get no WM_PAINT, so every
/// change goes through here.
fn render_pill() {
    let h = hw();
    if !shown(h.pill) { return; }
    let mut r = RECT::default();
    if unsafe { GetWindowRect(h.pill, &mut r) }.is_err() { return; }
    let (pw, ph) = ((r.right - r.left).max(1) as u32, (r.bottom - r.top).max(1) as u32);
    let hot = PILL_HOT.with(|c| c.get());
    PILL.with(|p| {
        let mut p = p.borrow_mut();
        let l = p.get_or_insert_with(|| Layered::new(h.pill));
        l.set_dpi(win::dpi_for(h.pill));
        l.resize(pw, ph);
        let (dw, dh) = l.dip();
        let level = PILL_LEVEL.with(|c| c.get());
        with(|a| l.draw(r.left, r.top, |c| views::draw_pill(c, a, dw, dh, hot, level)));
    });
}

/// Keep the pill above the taskbar: clicking the taskbar raises it over other
/// topmost windows, which hid the pill until the next minute tick.
fn raise_pill() {
    let h = hw();
    if shown(h.pill) {
        unsafe { let _ = SetWindowPos(h.pill, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE); }
    }
}

// ---- painting ---------------------------------------------------------------------------

fn paint(hwnd: HWND, f: impl FnOnce(&Canvas, &mut App, f32, f32)) {
    unsafe {
        let mut ps = PAINTSTRUCT::default();
        BeginPaint(hwnd, &mut ps);
        let mut rc = RECT::default();
        let _ = GetClientRect(hwnd, &mut rc);
        let (pw, ph) = ((rc.right - rc.left).max(1) as u32, (rc.bottom - rc.top).max(1) as u32);
        SURF.with(|m| {
            let mut m = m.borrow_mut();
            let s = m.entry(hwnd.0 as isize).or_insert_with(|| Surface::new(hwnd));
            s.set_dpi(if hwnd == hw().widget { widget_dpi(hwnd) } else { win::dpi_for(hwnd) });
            if s.px != (pw, ph) { s.resize(pw, ph); }
            let (dw, dh) = s.dip();
            with(|a| s.draw(|c| f(c, a, dw, dh)));
        });
        let _ = EndPaint(hwnd, &ps);
    }
}

/// The desktop widget draws at the monitor DPI times the user's size setting.
fn widget_dpi(hwnd: HWND) -> u32 {
    let k = with(|a| a.s.widget_size.scale()).unwrap_or(1.0);
    (win::dpi_for(hwnd) as f32 * k).round() as u32
}

/// Free the render target of a hidden window so an idle process stays small.
fn release_surface(hwnd: HWND) { SURF.with(|m| { m.borrow_mut().remove(&(hwnd.0 as isize)); }); }

// ---- window creation --------------------------------------------------------------------

fn register(name: PCWSTR, proc: WNDPROC, icon: HICON) {
    unsafe {
        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: proc,
            hInstance: win::hinstance(),
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            hIcon: icon,
            hIconSm: tray::star_icon(),
            lpszClassName: name,
            ..Default::default()
        };
        RegisterClassExW(&wc);
    }
}

fn create(class: PCWSTR, ex: WINDOW_EX_STYLE, style: WINDOW_STYLE, w_: i32, h_: i32) -> HWND {
    unsafe {
        CreateWindowExW(ex, class, w!("3ibada"), style, 0, 0, w_, h_, None, None, Some(win::hinstance()), None).unwrap_or_default()
    }
}

pub fn create_all(icon: HICON) {
    register(w!("Ibada.Core"), Some(core_proc), icon);
    register(w!("Ibada.Pill"), Some(pill_proc), icon);
    register(w!("Ibada.Flyout"), Some(flyout_proc), icon);
    register(w!("Ibada.Widget"), Some(widget_proc), icon);
    register(w!("Ibada.Banner"), Some(banner_proc), icon);
    register(w!("Ibada.Studio"), Some(studio_proc), icon);
    let tool = WS_EX_TOOLWINDOW | WS_EX_TOPMOST;
    let core = create(w!("Ibada.Core"), WINDOW_EX_STYLE(0), WS_OVERLAPPED, 0, 0);
    let pill = create(w!("Ibada.Pill"), tool | WS_EX_NOACTIVATE | WS_EX_LAYERED, WS_POPUP, 100, 40);
    let flyout = create(w!("Ibada.Flyout"), tool, WS_POPUP, 100, 100);
    let widget = create(w!("Ibada.Widget"), WS_EX_TOOLWINDOW | WS_EX_LAYERED | WS_EX_NOACTIVATE, WS_POPUP, 100, 100);
    let banner = create(w!("Ibada.Banner"), tool | WS_EX_NOACTIVATE, WS_POPUP, 100, 100);
    set_hw(|h| { h.core = core; h.pill = pill; h.flyout = flyout; h.widget = widget; h.banner = banner; });
    for w in [flyout, widget, banner] { win::round_corners(w); }
}

// ---- layout -----------------------------------------------------------------------------

pub fn layout_pill() { layout_pill_with(false) }

/// Place the pill on the taskbar. `rescan` takes a fresh look at the taskbar buttons,
/// which move when apps open and close.
fn layout_pill_with(rescan: bool) {
    let h = hw();
    let want = with(|a| a.s.pill_enabled && !a.paused && !a.fullscreen).unwrap_or(false);
    let tb = if want { if rescan { win::taskbar_rescan() } else { win::taskbar() } } else { None };
    // An auto-hide taskbar is watched while it exists, so the pill follows it in and out.
    let core = h.core;
    unsafe {
        if tb.as_ref().is_some_and(|t| t.autohide) { SetTimer(Some(core), T_AUTOHIDE, 300, None); }
        else { let _ = KillTimer(Some(core), T_AUTOHIDE); }
    }
    AUTOHIDDEN.with(|c| c.set(tb.as_ref().is_some_and(|t| t.hidden)));
    let Some(tb) = tb.filter(|t| !t.hidden) else {
        unsafe { let _ = ShowWindow(h.pill, SW_HIDE); }
        PILL.with(|p| *p.borrow_mut() = None);
        return;
    };
    let Some((place, off)) = with(|a| (a.s.pill_place, a.s.pill_offset)) else { return };
    let off_px = px(off as f32, tb.dpi);
    let (x, y, wp, hp, level) = if tb.horizontal {
        let bar_px = tb.rect.bottom - tb.rect.top;
        let bar_dip = bar_px as f32 * 96.0 / tb.dpi as f32;
        let Some(sizes) = with(|a| (0..views::PILL_LEVELS).map(|l| views::pill_size(a, bar_dip, l)).collect::<Vec<_>>()) else { return };
        let widths: Vec<i32> = sizes.iter().map(|s| px(s.0, tb.dpi)).collect();
        let bar = crate::place::Bar { clock: tb.clock_edge, start: tb.start_edge, busy: tb.busy.clone() };
        let (x, level) = crate::place::place(&bar, place, &widths, off_px, px(6.0, tb.dpi));
        let hp = px(sizes[level].1, tb.dpi);
        let x = x.clamp(tb.rect.left, (tb.rect.right - widths[level]).max(tb.rect.left));
        let mirrored = tb.clock_edge < tb.start_edge;
        let d = if mirrored { x - tb.clock_edge } else { tb.clock_edge - x - widths[level] };
        PILL_SPOT.with(|s| s.set((d, mirrored)));
        (x, tb.rect.top + (bar_px - hp) / 2, widths[level], hp, level)
    } else {
        // A taskbar on the left or right edge: a tall pill above the clock.
        let bar_px = tb.rect.right - tb.rect.left;
        let bar_dip = bar_px as f32 * 96.0 / tb.dpi as f32;
        let Some((wd, hd)) = with(|a| views::pill_size_vertical(a, bar_dip)) else { return };
        let (wp, hp) = (px(wd, tb.dpi), px(hd, tb.dpi));
        let y = (tb.clock_edge - hp - off_px).max(tb.rect.top);
        (tb.rect.left + (bar_px - wp) / 2, y, wp, hp, views::PILL_VERTICAL)
    };
    PILL_LEVEL.with(|c| c.set(level));
    unsafe {
        let _ = SetWindowPos(h.pill, Some(HWND_TOPMOST), x, y, wp, hp, SWP_NOACTIVATE | SWP_SHOWWINDOW);
    }
    render_pill();
}

pub fn layout_widget() {
    let h = hw();
    let Some((on, x, y, op, hidden)) = with(|a| (a.s.widget_enabled, a.s.widget_x, a.s.widget_y, a.s.widget_opacity, a.fullscreen || a.paused)) else { return };
    if !on || hidden {
        unsafe { let _ = ShowWindow(h.widget, SW_HIDE); }
        release_surface(h.widget);
        return;
    }
    let dpi = widget_dpi(h.widget);
    let Some((wd, hd)) = with(|a| views::widget_size(a)) else { return };
    let (wp, hp) = (px(wd, dpi), px(hd, dpi));
    let wa = win::work_area();
    let x = x.unwrap_or(wa.right - wp - px(24.0, dpi)).clamp(wa.left - wp / 2, wa.right - wp / 2);
    let y = y.unwrap_or(wa.top + px(24.0, dpi)).clamp(wa.top, wa.bottom - hp / 2);
    unsafe {
        let _ = SetLayeredWindowAttributes(h.widget, COLORREF(0), (op as u32 * 255 / 100).clamp(60, 255) as u8, LWA_ALPHA);
        let _ = SetWindowPos(h.widget, Some(HWND_BOTTOM), x, y, wp, hp, SWP_NOACTIVATE | SWP_SHOWWINDOW);
        let _ = InvalidateRect(Some(h.widget), None, false);
    }
}

fn show_flyout() {
    let h = hw();
    let dpi = win::dpi_for(h.pill);
    let (wp, hp) = (px(views::FLYOUT_W, dpi), px(views::FLYOUT_H, dpi));
    let mut pr = RECT::default();
    let have_pill = shown(h.pill) && unsafe { GetWindowRect(h.pill, &mut pr).is_ok() };
    let tb = win::taskbar();
    let wa = win::work_area();
    let (x, y) = if have_pill {
        let bottom = tb.map(|t| t.at_bottom).unwrap_or(true);
        let x = (pr.right - wp).clamp(wa.left + 8, (wa.right - wp - 8).max(wa.left + 8));
        let y = if bottom { pr.top - hp - px(10.0, dpi) } else { pr.bottom + px(10.0, dpi) };
        (x, y)
    } else {
        (wa.right - wp - px(12.0, dpi), wa.bottom - hp - px(12.0, dpi))
    };
    with(|a| a.flyout_visible = true);
    unsafe {
        let _ = SetWindowPos(h.flyout, Some(HWND_TOPMOST), x, y.max(wa.top), wp, hp, SWP_SHOWWINDOW);
        let _ = SetForegroundWindow(h.flyout);
    }
    rearm();
}

fn hide_flyout() {
    let h = hw();
    with(|a| a.flyout_visible = false);
    unsafe { let _ = ShowWindow(h.flyout, SW_HIDE); }
    release_surface(h.flyout);
    rearm();
}

fn toggle_flyout() {
    let h = hw();
    if shown(h.flyout) { hide_flyout(); return; }
    // A click on the pill deactivates the flyout first; ignore the click that closed it.
    let since = unsafe { GetTickCount() }.wrapping_sub(LAST_FLYOUT_HIDE.with(|c| c.get()));
    if since > 250 { show_flyout(); }
}

fn show_banner() {
    let h = hw();
    let dpi = win::dpi_for(h.banner);
    let (wp, hp) = (px(views::BANNER_W, dpi), px(views::BANNER_H, dpi));
    let wa = win::work_area();
    unsafe {
        let _ = SetWindowPos(h.banner, Some(HWND_TOPMOST), wa.right - wp - px(16.0, dpi), wa.top + px(16.0, dpi), wp, hp, SWP_NOACTIVATE | SWP_SHOWWINDOW);
        let _ = InvalidateRect(Some(h.banner), None, false);
        SetTimer(Some(h.core), T_BANNER, 25_000, None);
    }
}

/// The banner leaves after 25 s, but not while an adhan is still playing: it holds the
/// mute button, and a three-minute adhan with no way to stop it is unkind.
fn banner_timeout() {
    if sound::playing() {
        unsafe { SetTimer(Some(hw().core), T_BANNER, 3_000, None); }
        return;
    }
    hide_banner();
}

/// Fetch the chosen recorded sound if it is not on disk yet.
static SOUND_BUSY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
thread_local! { static SOUND_TEST: Cell<Option<Sound>> = const { Cell::new(None) }; }
pub fn sound_busy() -> bool { SOUND_BUSY.load(std::sync::atomic::Ordering::SeqCst) }

fn ensure_sound(s: Sound) {
    use std::sync::atomic::Ordering;
    let Some(t) = sound::track(s) else { return };
    if sound::ready(t.sound) || SOUND_BUSY.swap(true, Ordering::SeqCst) { return; }
    let core = hw().core.0 as isize;
    std::thread::spawn(move || {
        let ok = sound::download(t);
        SOUND_BUSY.store(false, Ordering::SeqCst);
        unsafe { let _ = PostMessageW(Some(HWND(core as *mut _)), WM_SOUND, WPARAM(ok as usize), LPARAM(0)); }
    });
}

/// Fetch the main and the Fajr recordings, one at a time (the second on its own next turn).
fn ensure_all_sounds() {
    let (main, fajr) = with(|a| (a.s.sound, a.s.fajr_sound)).unwrap_or((Sound::Melodic, None));
    if !sound::ready(main) { ensure_sound(main); } else if let Some(f) = fajr { ensure_sound(f); }
}

fn test_sound() {
    if sound::playing() { sound::stop(); return; }
    // In the Fajr picker, Test plays the Fajr choice.
    let (m, c) = with(|a| (a.s.adhan_sound(a.ui.picker == Some(Picker::FajrSound)), a.s.custom_sound.clone())).unwrap_or((Sound::Melodic, None));
    if !sound::ready(m) {
        // Play it as soon as it arrives.
        SOUND_TEST.with(|t| t.set(Some(m)));
        ensure_sound(m);
        return;
    }
    sound::play(m, c.as_deref());
}

fn hide_banner() {
    let h = hw();
    unsafe { let _ = KillTimer(Some(h.core), T_BANNER); let _ = ShowWindow(h.banner, SW_HIDE); }
    release_surface(h.banner);
    with(|a| a.banner = None);
}

pub fn show_studio(tab: Option<Tab>) {
    let mut h = hw();
    // The light rises in the logo each time the window comes up.
    if !shown(h.studio) { crate::anim::kick(crate::anim::key("open"), 900.0); }
    let dpi = win::dpi_for(HWND::default());
    if !live(h.studio) {
        let (w_, h_) = (px(1010.0, dpi), px(670.0, dpi));
        let studio = create(w!("Ibada.Studio"), WS_EX_APPWINDOW, WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN, w_, h_);
        unsafe {
            let wa = win::work_area();
            let _ = SetWindowPos(studio, None, wa.left + ((wa.right - wa.left) - w_) / 2, wa.top + ((wa.bottom - wa.top) - h_) / 2, w_, h_, SWP_NOZORDER | SWP_NOACTIVATE);
            let edit = CreateWindowExW(WINDOW_EX_STYLE(0), w!("EDIT"), PCWSTR::null(), WS_CHILD | WINDOW_STYLE(ES_AUTOHSCROLL as u32), 0, 0, 10, 10, Some(studio), Some(HMENU(1 as _)), Some(win::hinstance()), None).unwrap_or_default();
            set_hw(|x| { x.studio = studio; x.edit = edit; });
            with(|a| a.ui.edit = edit);
        }
        h = hw();
        let dark = with(|a| a.dark).unwrap_or(false);
        win::dark_title_bar(h.studio, dark);
        position_edit();
    }
    if let Some(t) = tab { with(|a| a.ui.tab = t); }
    with(|a| a.studio_visible = true);
    check_shortcuts();
    sync_edit();
    unsafe {
        let _ = ShowWindow(h.studio, SW_SHOW);
        if IsIconic(h.studio).as_bool() { let _ = ShowWindow(h.studio, SW_RESTORE); }
        // Windows refuses focus theft from a fresh launch; a topmost flip still raises the window.
        let _ = SetWindowPos(h.studio, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE);
        let _ = SetWindowPos(h.studio, Some(HWND_NOTOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE);
        let _ = SetForegroundWindow(h.studio);
        let _ = InvalidateRect(Some(h.studio), None, false);
    }
    rearm();
    start_fetch();
}

fn hide_studio() {
    let h = hw();
    with(|a| a.studio_visible = false);
    unsafe { let _ = ShowWindow(h.studio, SW_HIDE); }
    release_surface(h.studio);
    rearm();
    win::trim_memory();
}

fn position_edit() {
    let h = hw();
    if !live(h.edit) { return; }
    let dpi = win::dpi_for(h.studio);
    let e = studio::EDIT;
    // In right-to-left languages the window is mirrored: the box moves to the right and types right to left.
    let rtl = with(|a| a.s.lang.is_rtl()).unwrap_or(false);
    let mut rc = RECT::default();
    unsafe { let _ = GetClientRect(h.studio, &mut rc); }
    let wd = rc.right as f32 * 96.0 / dpi as f32;
    let ex = if rtl { wd - e.x - e.w } else { e.x };
    unsafe {
        let st = GetWindowLongPtrW(h.edit, GWL_STYLE) & !(ES_RIGHT as isize);
        let _ = SetWindowLongPtrW(h.edit, GWL_STYLE, if rtl { st | ES_RIGHT as isize } else { st });
        let xs = GetWindowLongPtrW(h.edit, GWL_EXSTYLE) & !(WS_EX_RTLREADING.0 as isize);
        let _ = SetWindowLongPtrW(h.edit, GWL_EXSTYLE, if rtl { xs | WS_EX_RTLREADING.0 as isize } else { xs });
        let _ = SetWindowPos(h.edit, None, px(ex + 10.0, dpi), px(e.y + 8.0, dpi), px(e.w - 20.0, dpi), px(e.h - 16.0, dpi), SWP_NOZORDER | SWP_FRAMECHANGED);
        let mut lf = LOGFONTW { lfHeight: -px(15.0, dpi), lfWeight: 400, ..Default::default() };
        for (i, ch) in "Segoe UI".encode_utf16().enumerate() { lf.lfFaceName[i] = ch; }
        let font = CreateFontIndirectW(&lf);
        SendMessageW(h.edit, WM_SETFONT, Some(WPARAM(font.0 as usize)), Some(LPARAM(1)));
    }
}

fn sync_edit() {
    let h = hw();
    if !live(h.edit) { return; }
    let on = with(|a| a.ui.tab == Tab::Place).unwrap_or(false);
    unsafe {
        let _ = ShowWindow(h.edit, if on { SW_SHOW } else { SW_HIDE });
        if on { let _ = SetFocus(Some(h.edit)); } else if live(h.studio) { let _ = SetFocus(Some(h.studio)); }
    }
}

// ---- timers -----------------------------------------------------------------------------

/// Arm the single tick timer: once per minute, or once per second only while the
/// Studio Today tab is on screen. Nothing runs while the session is locked or suspended.
pub fn rearm() {
    let h = hw();
    let Some((fast, paused)) = with(|a| (a.studio_visible && a.ui.tab == Tab::Today, a.paused)) else { return };
    unsafe {
        let _ = KillTimer(Some(h.core), T_TICK);
        if paused { return; }
        let st = win::local_now().secs;
        let ms = win::local_millis();
        let delay = if fast { 1000 - ms.min(999) + 5 } else { (60 - st % 60) * 1000 - ms.min(999) + 40 };
        SetTimer(Some(h.core), T_TICK, delay.max(20), None);
    }
}

fn tick() {
    let day_before = with(|a| a.now.date);
    let alerts = with(|a| {
        if a.paused { return Vec::new(); }
        let prev = a.last_minute;
        a.recompute();
        let cur = a.now.abs() / 60;
        a.last_minute = cur;
        let mut out = Vec::new();
        for m in (prev + 1).max(cur - 2)..=cur {
            let day_min = m.rem_euclid(1440) as u16;
            for al in crate::events::alerts_at(&a.today, &a.tomorrow, day_min, &a.s) {
                if a.fired.insert((m, al.key.1 as usize, al.key.0)) { out.push(al); }
            }
        }
        out
    }).unwrap_or_default();
    let lock_due = with(|a| { let key = (a.today.date, a.snap.current); let due = a.s.lock_enabled && a.last_lock != Some(key); if due { a.last_lock = Some(key); } due }).unwrap_or(false);
    if lock_due { run_lock_apply(); }
    ensure_pictures(false);
    if !with(|a| a.studio_visible).unwrap_or(false) { win::trim_memory(); }
    layout_pill();
    redraw_all();
    for al in alerts { alert(al); }
    // A new day: fetch next month ahead of time and pick up any new moon sighting,
    // even when the app runs for weeks without the Studio being opened.
    if with(|a| a.now.date) != day_before { start_fetch(); }
    rearm();
}

fn alert(al: crate::events::Alert) {
    let sound = al.sound;
    // key (0, 0) is the Fajr adhan.
    let mode = with(|a| a.s.adhan_sound(al.key == (0, Prayer::Fajr.idx() as u8))).unwrap_or(Sound::Silent);
    let audible = sound && mode != Sound::Silent;
    let custom = with(|a| { a.banner = Some(Banner { title: al.title, minute: al.minute, sub: al.sub, sound: audible }); a.s.custom_sound.clone() }).flatten();
    show_banner();
    if audible {
        sound::play(mode, custom.as_deref());
        if !sound::ready(mode) { ensure_sound(mode); }
    }
}

/// Look on disk for the Start menu and desktop shortcuts, for the Settings switches.
fn check_shortcuts() {
    use crate::shortcut::{exists, Place};
    let found = [exists(Place::StartMenu), exists(Place::Desktop)];
    with(|a| a.ui.shortcuts = found);
}

// ---- network ----------------------------------------------------------------------------

type FetchResult = (Location, Vec<(i32, u8, Vec<Day>)>);

pub fn start_fetch() {
    let job = with(|a| {
        if a.fetching { return None; }
        let months = a.months_to_fetch();
        // In Morocco the Hijri date follows moon-sighting announcements, so check them too.
        let hijri = a.s.location.morocco && a.store.hijri_stale();
        if months.is_empty() && !hijri { return None; }
        a.fetching = true;
        Some((a.s.location.clone(), months, hijri, a.store.dir().to_path_buf()))
    }).flatten();
    let Some((loc, months, hijri, dir)) = job else { return };
    let core = hw().core.0 as isize;
    std::thread::spawn(move || {
        if hijri { let _ = schedule::refresh_hijri(&dir, &win::http_get); }
        let out: Vec<_> = months.into_iter().map(|(y, m)| (y, m, schedule::fetch_month(&dir, &loc, y, m, &win::http_get))).collect();
        let boxed = Box::new((loc, out));
        unsafe { let _ = PostMessageW(Some(HWND(core as *mut _)), WM_FETCHED, WPARAM(0), LPARAM(Box::into_raw(boxed) as isize)); }
    });
    redraw_all();
}

fn on_fetched(lparam: isize) {
    let res: Box<FetchResult> = unsafe { Box::from_raw(lparam as *mut FetchResult) };
    let (loc, months) = *res;
    let (any_missing, changed) = with(|a| {
        a.fetching = false;
        let mut missing = false;
        a.store.reload_hijri();
        for (y, m, days) in months {
            // Stopgap times for Morocco count as missing: Habous is asked again later.
            if days.is_empty() || !schedule::official(&loc, &days) { missing = true; }
            if !days.is_empty() { a.store.insert(&loc, y, m, days); }
        }
        let same = a.s.location.morocco == loc.morocco && a.s.location.code == loc.code && (a.s.location.lat - loc.lat).abs() < 1e-6 && a.s.location.method == loc.method && a.s.location.asr_hanafi == loc.asr_hanafi;
        a.reload_schedule();
        (missing, !same)
    }).unwrap_or((false, false));
    let core = hw().core;
    unsafe {
        if any_missing { SetTimer(Some(core), T_RETRY, 30 * 60 * 1000, None); } else { let _ = KillTimer(Some(core), T_RETRY); }
    }
    if changed { start_fetch(); }
    layout_pill();
    redraw_all();
}

fn encode(s: &str) -> String {
    s.bytes().map(|b| if b.is_ascii_alphanumeric() || b == b'-' || b == b'_' || b == b'.' { (b as char).to_string() } else { format!("%{:02X}", b) }).collect()
}

fn start_online_search(query: String) {
    if query.trim().len() < 2 { return; }
    let core = hw().core.0 as isize;
    with(|a| a.ui.status = i18n::t(a.s.lang, i18n::K::Syncing).to_string());
    std::thread::spawn(move || {
        let url = format!("https://geocoding-api.open-meteo.com/v1/search?name={}&count=10&language=en&format=json", encode(query.trim()));
        let mut out: Vec<Location> = Vec::new();
        if let Some(body) = win::http_get(&url) {
            if let Ok(v) = serde_json::from_str::<serde_json::Value>(&body) {
                for it in v["results"].as_array().into_iter().flatten() {
                    let (Some(name), Some(lat), Some(lon)) = (it["name"].as_str(), it["latitude"].as_f64(), it["longitude"].as_f64()) else { continue };
                    let country = it["country"].as_str().unwrap_or("");
                    let cc = it["country_code"].as_str().unwrap_or("");
                    out.push(Location {
                        morocco: false, code: 0, name: name.into(), name_ar: name.into(), country: country.into(), lat, lon,
                        utc_min: Some((lon / 15.0).round() as i32 * 60), method: Method::for_country(cc, country), asr_hanafi: false, offsets: [0; PRAYERS],
                    });
                }
            }
        }
        let boxed = Box::new(out);
        unsafe { let _ = PostMessageW(Some(HWND(core as *mut _)), WM_ONLINE, WPARAM(0), LPARAM(Box::into_raw(boxed) as isize)); }
    });
}

// ---- actions ----------------------------------------------------------------------------

fn csv_export() {
    let msg = with(|a| {
        let (y, m) = a.ui.month;
        let days = a.store.month(&a.s.location, y, m, a.pc_offset);
        let mut s = String::from("Date,Hijri,Fajr,Chorouq,Dhuhr,Asr,Maghrib,Isha\n");
        for d in &days {
            s.push_str(&format!("{:04}-{:02}-{:02},{} {} {}", d.date.y, d.date.m, d.date.d, d.hijri.day, d.hijri.month_name(Lang::En), d.hijri.year));
            for p in Prayer::ALL { s.push_str(&format!(",{}", crate::time::fmt_hm(d.time(p), true))); }
            s.push('\n');
        }
        let dir = std::env::var_os("USERPROFILE").map(std::path::PathBuf::from).unwrap_or_else(std::env::temp_dir).join("Documents");
        let _ = std::fs::create_dir_all(&dir);
        let city: String = a.s.location.name.chars().filter(|c| c.is_alphanumeric()).collect();
        let path = dir.join(format!("3ibada-{city}-{y:04}-{m:02}.csv"));
        let ok = std::fs::write(&path, s).is_ok();
        a.ui.status = if ok { format!("{} {}", i18n::t(a.s.lang, i18n::K::Exported), path.display()) } else { "Export failed".into() };
    });
    let _ = msg;
}

fn choose_sound() {
    let h = hw();
    let mut buf = [0u16; 520];
    let filter: Vec<u16> = "Audio\0*.mp3;*.wav;*.m4a;*.wma;*.ogg\0All files\0*.*\0\0".encode_utf16().collect();
    let mut ofn = OPENFILENAMEW {
        lStructSize: std::mem::size_of::<OPENFILENAMEW>() as u32,
        hwndOwner: h.studio,
        lpstrFilter: PCWSTR(filter.as_ptr()),
        lpstrFile: windows::core::PWSTR(buf.as_mut_ptr()),
        nMaxFile: buf.len() as u32,
        Flags: OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_EXPLORER,
        ..Default::default()
    };
    if unsafe { GetOpenFileNameW(&mut ofn).as_bool() } {
        let n = buf.iter().position(|&c| c == 0).unwrap_or(0);
        let path = String::from_utf16_lossy(&buf[..n]);
        with(|a| { a.s.custom_sound = Some(path); a.s.sound = Sound::Custom; a.save(); });
    }
}

/// Win+Alt+P toggles the flyout from anywhere (Ctrl+Alt+P if Win+Alt+P is taken).
pub fn register_hotkey() {
    let h = hw();
    let on = with(|a| a.s.hotkey).unwrap_or(false);
    unsafe {
        let _ = UnregisterHotKey(Some(h.core), 1);
        if on && RegisterHotKey(Some(h.core), 1, MOD_WIN | MOD_ALT | MOD_NOREPEAT, 0x50).is_err() {
            let _ = RegisterHotKey(Some(h.core), 1, MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, 0x50);
        }
    }
}

static PIC_BUSY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Download the chosen picture (or all of them, for the picker) on a worker thread.
pub fn ensure_pictures(all: bool) {
    use std::sync::atomic::Ordering;
    let wanted: Vec<&'static crate::pictures::Pic> = if all {
        crate::pictures::PICS.iter().filter(|p| !crate::pictures::ready(p)).collect()
    } else {
        with(|a| crate::pictures::chosen(&a.s.picture, a.today.date.days())).flatten().filter(|p| !crate::pictures::ready(p)).into_iter().collect()
    };
    if wanted.is_empty() || PIC_BUSY.swap(true, Ordering::SeqCst) { return; }
    let core = hw().core.0 as isize;
    std::thread::spawn(move || {
        for p in wanted {
            if crate::pictures::download(p) {
                unsafe { let _ = PostMessageW(Some(HWND(core as *mut _)), WM_PICTURE, WPARAM(0), LPARAM(0)); }
            }
        }
        PIC_BUSY.store(false, Ordering::SeqCst);
    });
}

fn apply_fonts() {
    if let Some((ar, la, files)) = with(|a| (a.s.arabic_font.clone(), a.s.latin_font.clone(), a.s.font_files.clone())) {
        crate::gfx::set_fonts(&ar, &la, &files);
    }
}

fn load_font_file() -> bool {
    let h = hw();
    let mut buf = [0u16; 520];
    let filter: Vec<u16> = "Fonts\0*.ttf;*.otf;*.ttc\0\0".encode_utf16().collect();
    let mut ofn = OPENFILENAMEW {
        lStructSize: std::mem::size_of::<OPENFILENAMEW>() as u32, hwndOwner: h.studio, lpstrFilter: PCWSTR(filter.as_ptr()),
        lpstrFile: windows::core::PWSTR(buf.as_mut_ptr()), nMaxFile: buf.len() as u32, Flags: OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_EXPLORER,
        ..Default::default()
    };
    if !unsafe { GetOpenFileNameW(&mut ofn).as_bool() } { return false; }
    let n = buf.iter().position(|&c| c == 0).unwrap_or(0);
    let path = String::from_utf16_lossy(&buf[..n]);
    with(|a| if !a.s.font_files.contains(&path) { a.s.font_files.push(path); a.save(); });
    true
}

fn lock_job() -> Option<lockscreen::Job> {
    with(|a| {
        let base = if a.s.picture_on_lock { crate::pictures::chosen(&a.s.picture, a.today.date.days()).filter(|p| crate::pictures::ready(p)).map(crate::pictures::path) } else { None };
        lockscreen::Job { day: a.today, snap: a.snap, city: a.s.location.display(a.s.lang).to_string(), lang: a.s.lang, hour24: a.s.hour24, place: a.s.lock_place, base }
    })
}

fn run_lock_apply() {
    let Some(job) = lock_job() else { return };
    with(|a| a.ui.status = i18n::t(a.s.lang, i18n::K::Syncing).to_string());
    lockscreen::spawn(hw().core.0 as isize, move || lockscreen::apply(&job).map(|_| "OK".to_string()));
}

fn run_lock_restore() {
    lockscreen::spawn(hw().core.0 as isize, || lockscreen::restore().map(|_| "RESTORED".to_string()));
}

fn step(v: i32, d: i32, lo: i32, hi: i32) -> i32 { (v + d).clamp(lo, hi) }

pub fn apply(act: Act) {
    #[derive(Default)]
    struct Fx { sound: bool, banner_close: bool, fonts: bool, pics_all: bool, pics_one: bool, load_font: bool, open_fonts: Option<Picker>, hotkey: bool, lock_apply: bool, lock_restore: bool, layout: bool, reload: bool, tab: bool, test: bool, choose: bool, export: bool, online: Option<String>, autostart: Option<bool>, theme: bool, rearm: bool, shortcuts: Vec<(crate::shortcut::Place, bool)> }
    let mut fx = Fx::default();
    with(|a| {
        match act {
            Act::Tab(t) => {
                if a.ui.tab != t { crate::anim::kick(crate::anim::key("tab"), 300.0); }
                a.ui.tab = t; a.ui.scroll = [0.0; 3]; a.ui.status.clear(); fx.tab = true; fx.rearm = true;
            }
            Act::Mark(p) => {
                if let Some(i) = crate::log::index(p) {
                    let d = a.now.date.days();
                    a.log.toggle(d, i);
                    a.log.save();
                    crate::anim::pop(crate::anim::key(("mark", d, i)), 420.0);
                }
            }
            Act::MarkDay(d, i) => {
                a.log.toggle(d, i as usize);
                a.log.save();
                crate::anim::pop(crate::anim::key(("mark", d, i as usize)), 420.0);
            }
            Act::Count => {
                let full = a.ui.tasbih_seq && a.ui.tasbih >= 100;
                a.ui.tasbih = if full { 1 } else { a.ui.tasbih + 1 };
                crate::anim::kick(crate::anim::key("count"), 220.0);
            }
            Act::CountReset => { a.ui.tasbih = 0; }
            Act::TasbihSeq(v) => { a.ui.tasbih_seq = v; a.ui.tasbih = 0; }
            Act::Lang(l) => { a.s.lang = l; fx.layout = true; }
            Act::Theme(t) => { a.s.theme = t; fx.theme = true; }
            Act::Hour24 => { a.s.hour24 = !a.s.hour24; fx.layout = true; }
            Act::Pill => { a.s.pill_enabled = !a.s.pill_enabled; fx.layout = true; }
            Act::PillShift(d) => { a.s.pill_offset = step(a.s.pill_offset, d, 0, 2000); fx.layout = true; }
            Act::PillPlace(p) => { a.s.pill_place = p; fx.layout = true; }
            Act::PillPart(bit) => { a.s.pill_show ^= bit; fx.layout = true; }
            Act::WidgetPart(bit) => { a.s.widget_show ^= bit; fx.layout = true; }
            Act::WidgetSize(z) => { a.s.widget_size = z; fx.layout = true; }
            Act::Widget => { a.s.widget_enabled = !a.s.widget_enabled; fx.layout = true; }
            Act::WidgetLock => a.s.widget_locked = !a.s.widget_locked,
            Act::Opacity(d) => { a.s.widget_opacity = step(a.s.widget_opacity as i32, d, 40, 100) as u8; fx.layout = true; }
            Act::Autostart => { a.s.autostart = !a.s.autostart; fx.autostart = Some(a.s.autostart); }
            Act::Shortcut(p) => {
                let i = p as usize;
                fx.shortcuts.push((p, !a.ui.shortcuts[i]));
                a.s.shortcut_offer_done = true;
            }
            Act::ShortcutOffer(yes) => {
                a.s.shortcut_offer_done = true;
                if yes { fx.shortcuts = vec![(crate::shortcut::Place::StartMenu, true), (crate::shortcut::Place::Desktop, true)]; }
            }
            Act::SoundMode(m) => { a.s.sound = m; fx.sound = true; if a.ui.picker == Some(Picker::Sound) && m != Sound::Custom { a.ui.picker = None; } if m == Sound::Custom && a.s.custom_sound.is_none() { fx.choose = true; } }
            Act::FajrSound(m) => { a.s.fajr_sound = m; fx.sound = true; if m != Some(Sound::Custom) { a.ui.picker = None; } if m == Some(Sound::Custom) && a.s.custom_sound.is_none() { fx.choose = true; } }
            Act::TestSound => fx.test = true,
            Act::HadithStep(d) => {
                let n = crate::hadith::count().max(1) as i64;
                let cur = a.ui.hadith.unwrap_or_else(|| crate::hadith::of_day(a.now.date.days())) as i64;
                let next = if d == 0 { None } else { Some((cur + d as i64).rem_euclid(n) as usize) };
                if next != a.ui.hadith { crate::anim::kick(crate::anim::key("hadith"), 240.0); }
                a.ui.hadith = next;
            }
            Act::BannerMute => { sound::stop(); if let Some(b) = a.banner.as_mut() { b.sound = false; } }
            Act::BannerClose => fx.banner_close = true,
            Act::ChooseSound => fx.choose = true,
            Act::Reminder(d) => a.s.reminder_min = step(a.s.reminder_min as i32, d, 0, 60) as u32,
            Act::Alert(i) => a.s.alerts[i] = !a.s.alerts[i],
            Act::Method(m) => { a.s.location.method = m; fx.reload = true; }
            Act::Madhab(m) => { a.s.set_madhab(m); fx.reload = true; }
            Act::Offset(i, d) => { a.s.location.offsets[i] = step(a.s.location.offsets[i] as i32, d, -30, 30) as i16; fx.reload = true; }
            Act::City(i) => { a.s.location = catalog::city_location(&crate::cities::CITIES[i], &a.s.location); fx.reload = true; }
            Act::World(i) => {
                // Keep the user's school and minute adjustments when moving to another city.
                if let Some(l) = a.ui.online.get(i).cloned() { a.s.location = Location { offsets: a.s.location.offsets, asr_hanafi: a.s.location.asr_hanafi, ..l }; fx.reload = true; }
            }
            Act::SearchOnline => fx.online = Some(a.ui.query.clone()),
            Act::MonthStep(d) => {
                let (mut y, mut m) = a.ui.month;
                let n = y * 12 + (m as i32 - 1) + d;
                y = n.div_euclid(12);
                m = (n.rem_euclid(12) + 1) as u8;
                a.ui.month = (y, m);
                a.ui.scroll[0] = 0.0;
                a.ui.status.clear();
                fx.reload = true;
            }
            Act::Export => fx.export = true,
            Act::OpenStudio => {}
            Act::LockToggle => { a.s.lock_enabled = !a.s.lock_enabled; fx.lock_apply = a.s.lock_enabled; }
            Act::LockPlace(p) => { a.s.lock_place = p; fx.lock_apply = a.s.lock_enabled; }
            Act::LockApply => fx.lock_apply = true,
            Act::Ramadan => a.s.ramadan_mode = !a.s.ramadan_mode,
            Act::ImsakMin(d) => a.s.imsak_min = step(a.s.imsak_min as i32, d, 0, 30) as u8,
            Act::SuhoorMin(d) => a.s.suhoor_min = step(a.s.suhoor_min as i32, d, 0, 120) as u8,
            Act::Friday => a.s.friday_reminders = !a.s.friday_reminders,
            Act::Adhkar => a.s.adhkar_reminders = !a.s.adhkar_reminders,
            Act::Events => a.s.event_reminders = !a.s.event_reminders,
            Act::Hotkey => { a.s.hotkey = !a.s.hotkey; fx.hotkey = true; }
            Act::OpenPicker(k) => {
                crate::anim::kick(crate::anim::key("picker"), 260.0); a.ui.picker = Some(k); a.ui.picker_scroll = 0.0;
                match k { Picker::Picture => fx.pics_all = true, Picker::Sound | Picker::FajrSound => {}, _ => fx.open_fonts = Some(k) }
            }
            Act::ClosePicker => a.ui.picker = None,
            Act::PickFont(i) => {
                let name = if i == usize::MAX { String::new() } else { a.ui.font_list.get(i).cloned().unwrap_or_default() };
                if a.ui.picker == Some(Picker::Latin) { a.s.latin_font = name; } else { a.s.arabic_font = name; }
                a.ui.picker = None;
                fx.fonts = true; fx.layout = true;
            }
            Act::PickPicture(v) => {
                a.s.picture = match v { -2 => "none".into(), -1 => "daily".into(), k => crate::pictures::PICS[k as usize].id.into() };
                a.ui.picker = None;
                fx.pics_one = true;
            }
            Act::LoadFont => fx.load_font = true,
            Act::PicLock => { a.s.picture_on_lock = !a.s.picture_on_lock; fx.lock_apply = a.s.lock_enabled; }
            Act::LockRestore => { fx.lock_restore = true; a.s.lock_enabled = false; }
        }
        a.save();
        if fx.reload { a.reload_schedule(); }
    });
    if fx.theme { refresh_theme(); }
    if let Some(on) = fx.autostart { win::set_autostart(on); }
    if !fx.shortcuts.is_empty() {
        for (p, on) in fx.shortcuts { if on { crate::shortcut::create(p); } else { crate::shortcut::remove(p); } }
        check_shortcuts();
    }
    if fx.test { test_sound(); }
    if fx.sound { sound::stop(); ensure_all_sounds(); }
    if fx.banner_close { hide_banner(); sound::stop(); }
    if fx.choose { choose_sound(); }
    if fx.export { csv_export(); }
    if fx.load_font {
        let before = crate::gfx::with_gfx(|g| g.families(false));
        if load_font_file() {
            apply_fonts();
            // Open the list the new font belongs to: Arabic if it has Arabic letters, Latin otherwise.
            let added: Vec<String> = crate::gfx::with_gfx(|g| g.families(false)).into_iter().filter(|f| !before.contains(f)).collect();
            let arabic = crate::gfx::with_gfx(|g| g.families(true));
            let k = if added.iter().any(|f| arabic.contains(f)) { Picker::Arabic } else { Picker::Latin };
            with(|a| { a.ui.picker = Some(k); a.ui.picker_scroll = 0.0; });
            fx.open_fonts = Some(k);
        }
    }
    if fx.fonts { apply_fonts(); }
    if let Some(k) = fx.open_fonts {
        let list = crate::gfx::with_gfx(|g| g.families(k == Picker::Arabic));
        with(|a| a.ui.font_list = list);
    }
    if fx.pics_all { ensure_pictures(true); }
    if fx.pics_one { ensure_pictures(false); }
    if fx.hotkey { register_hotkey(); }
    if fx.lock_apply { run_lock_apply(); }
    if fx.lock_restore { run_lock_restore(); }
    if let Some(q) = fx.online { start_online_search(q); }
    if fx.tab { sync_edit(); }
    if fx.layout || fx.reload { layout_pill(); layout_widget(); position_edit(); }
    if fx.reload { start_fetch(); }
    if fx.rearm { rearm(); }
    update_tip();
    redraw_all();
}

fn refresh_theme() {
    let dark = with(|a| { a.dark = resolve_dark(a.s.theme); a.taskbar_dark = win::taskbar_prefers_dark(); a.dark }).unwrap_or(false);
    let h = hw();
    if live(h.studio) { win::dark_title_bar(h.studio, dark); }
    redraw_all();
}

fn update_tip() {
    let tip = with(|a| {
        let l = a.s.lang;
        format!("3ibada · {} {} · {}", i18n::prayer(l, a.snap.next), crate::time::fmt_hm(a.snap.next_minute, a.s.hour24), a.s.location.display(l))
    });
    if let Some(t) = tip { tray::set_tip(hw().core, &t); }
}

fn context_menu(from: HWND) {
    let l = lang_now();
    let (widget_on, lock) = with(|a| (a.s.widget_enabled, a.s.widget_locked)).unwrap_or((false, false));
    let items = vec![
        (1, i18n::t(l, i18n::K::OpenStudio).to_string(), false),
        (2, i18n::t(l, i18n::K::Widget).to_string(), widget_on),
        (3, i18n::t(l, i18n::K::WidgetLock).to_string(), lock),
        (0, String::new(), false),
        (9, i18n::t(l, i18n::K::Quit).to_string(), false),
    ];
    match tray::menu(from, &items) {
        1 => show_studio(None),
        2 => apply(Act::Widget),
        3 => apply(Act::WidgetLock),
        9 => unsafe { PostQuitMessage(0) },
        _ => {}
    }
}

// ---- window procedures ------------------------------------------------------------------

unsafe extern "system" fn core_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_TIMER => {
            match wp.0 {
                T_TICK => tick(),
                T_RETRY => start_fetch(),
                T_BANNER => banner_timeout(),
                T_ZORDER => {
                    unsafe { let _ = KillTimer(Some(hwnd), T_ZORDER); }
                    raise_pill();
                    // Apps opened or closed: taskbar buttons may have moved.
                    layout_pill_with(true);
                }
                T_AUTOHIDE => {
                    let hidden = win::taskbar().is_some_and(|t| t.hidden);
                    if hidden != AUTOHIDDEN.with(|c| c.get()) { layout_pill(); }
                }
                _ => {}
            }
            LRESULT(0)
        }
        WM_FETCHED => { on_fetched(lp.0); LRESULT(0) }
        WM_ONLINE => {
            let list: Box<Vec<Location>> = unsafe { Box::from_raw(lp.0 as *mut Vec<Location>) };
            with(|a| {
                let mut merged = catalog::search_world(&a.ui.query);
                for l in *list { if !merged.iter().any(|m| (m.lat - l.lat).abs() < 0.05 && (m.lon - l.lon).abs() < 0.05) { merged.push(l); } }
                a.ui.online = merged;
                a.ui.status.clear();
            });
            redraw_all();
            LRESULT(0)
        }
        WM_SHOW_STUDIO => { show_studio(None); LRESULT(0) }
        WM_HOTKEY => { toggle_flyout(); LRESULT(0) }
        WM_PICTURE => { redraw_all(); LRESULT(0) }
        WM_SOUND => {
            if let Some(m) = SOUND_TEST.with(|t| t.take()).filter(|_| wp.0 != 0) {
                let c = with(|a| a.s.custom_sound.clone()).flatten();
                sound::play(m, c.as_deref());
            }
            if wp.0 != 0 { ensure_all_sounds(); }
            redraw_all();
            LRESULT(0)
        }
        WM_LOCKDONE => {
            let m = lockscreen::MESSAGE.lock().map(|g| g.clone()).unwrap_or_default();
            with(|a| {
                let l = a.s.lang;
                // Only the Settings tab shows lock-screen results.
                if a.ui.tab != Tab::Settings { return; }
                a.ui.status = if let Some(e) = m.strip_prefix("ERR ") { format!("{} ({})", i18n::t(l, i18n::K::LockFailed), e.chars().take(80).collect::<String>()) }
                    else if m == "RESTORED" { i18n::t(l, i18n::K::LockRestored).to_string() } else { i18n::t(l, i18n::K::LockDone).to_string() };
            });
            redraw_all();
            LRESULT(0)
        }
        WM_FOREGROUND => {
            let h = hw();
            let fs = win::foreground_is_fullscreen(&[h.core, h.pill, h.flyout, h.widget, h.banner, h.studio]);
            let changed = with(|a| { let c = a.fullscreen != fs; a.fullscreen = fs; c }).unwrap_or(false);
            if changed { layout_pill(); layout_widget(); }
            if !fs {
                raise_pill();
                // The taskbar raises itself a moment after it takes focus; answer once more.
                unsafe { SetTimer(Some(hwnd), T_ZORDER, 250, None); }
            }
            LRESULT(0)
        }
        tray::WM_TRAY => {
            match (lp.0 & 0xFFFF) as u32 {
                WM_LBUTTONUP => show_studio(None),
                WM_RBUTTONUP => context_menu(hwnd),
                _ => {}
            }
            LRESULT(0)
        }
        WM_POWERBROADCAST => {
            match wp.0 as u32 {
                4 => { with(|a| a.paused = true); rearm(); }            // PBT_APMSUSPEND
                18 | 7 => { with(|a| a.paused = false); tick(); }       // resume automatic / resume suspend
                _ => {}
            }
            LRESULT(1)
        }
        0x02B1 => { // WM_WTSSESSION_CHANGE
            match wp.0 {
                7 => { with(|a| a.paused = true); rearm(); }  // lock
                8 => { with(|a| a.paused = false); tick(); }  // unlock
                _ => {}
            }
            LRESULT(0)
        }
        WM_SETTINGCHANGE | WM_DISPLAYCHANGE | WM_DPICHANGED => {
            refresh_theme();
            layout_pill();
            layout_widget();
            LRESULT(0)
        }
        WM_DESTROY => { tray::remove(hwnd); unsafe { PostQuitMessage(0) }; LRESULT(0) }
        m if m == TASKBAR_CREATED.with(|t| t.get()) && m != 0 => {
            tray::add(hwnd, "3ibada");
            update_tip();
            layout_pill();
            LRESULT(0)
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wp, lp) },
    }
}

unsafe extern "system" fn pill_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_PAINT => { unsafe { let _ = ValidateRect(Some(hwnd), None); } render_pill(); LRESULT(0) }
        WM_ERASEBKGND => LRESULT(1),
        WM_LBUTTONDOWN => {
            if unsafe { GetKeyState(VK_SHIFT.0 as i32) } < 0 {
                let mut pt = POINT::default();
                unsafe { let _ = GetCursorPos(&mut pt); SetCapture(hwnd); }
                // Dragging pins the pill to the clock side, starting where it is now.
                let (d, _) = PILL_SPOT.with(|s| s.get());
                let off = (d as f32 * 96.0 / win::dpi_for(hwnd) as f32).round() as i32;
                with(|a| { a.s.pill_place = crate::model::PillPlace::Clock; a.s.pill_offset = off.clamp(0, 2000); });
                DRAG.with(|d| d.set(Some((pt.x, off))));
            }
            LRESULT(0)
        }
        WM_MOUSEMOVE => {
            if let Some((x0, off0)) = DRAG.with(|d| d.get()) {
                let mut pt = POINT::default();
                unsafe { let _ = GetCursorPos(&mut pt); }
                let dpi = win::dpi_for(hwnd) as f32;
                let (_, mirrored) = PILL_SPOT.with(|s| s.get());
                let moved = if mirrored { pt.x - x0 } else { x0 - pt.x };
                let off = (off0 as f32 + moved as f32 * 96.0 / dpi).round() as i32;
                with(|a| a.s.pill_offset = off.clamp(0, 2000));
                layout_pill();
            } else if !PILL_HOT.with(|c| c.replace(true)) {
                let mut t = TRACKMOUSEEVENT { cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: hwnd, dwHoverTime: 0 };
                unsafe { let _ = TrackMouseEvent(&mut t); }
                render_pill();
            }
            LRESULT(0)
        }
        WM_MOUSELEAVE => { PILL_HOT.with(|c| c.set(false)); render_pill(); LRESULT(0) }
        WM_LBUTTONUP => {
            if DRAG.with(|d| d.take()).is_some() {
                unsafe { let _ = ReleaseCapture(); }
                with(|a| a.save());
            } else {
                toggle_flyout();
            }
            LRESULT(0)
        }
        WM_RBUTTONUP => { context_menu(hwnd); LRESULT(0) }
        _ => unsafe { DefWindowProcW(hwnd, msg, wp, lp) },
    }
}

unsafe extern "system" fn flyout_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_PAINT => { paint(hwnd, |c, a, w, h| views::draw_flyout(c, a, w, h)); LRESULT(0) }
        WM_ERASEBKGND => LRESULT(1),
        WM_ACTIVATE => {
            if (wp.0 & 0xFFFF) == 0 { // WA_INACTIVE
                LAST_FLYOUT_HIDE.with(|c| c.set(unsafe { GetTickCount() }));
                hide_flyout();
            }
            LRESULT(0)
        }
        WM_LBUTTONUP => {
            let dpi = win::dpi_for(hwnd) as f32;
            let y = win::hiword(lp.0) as f32 * 96.0 / dpi;
            if y >= views::FLYOUT_H - views::FLYOUT_FOOT { hide_flyout(); show_studio(None); }
            LRESULT(0)
        }
        WM_KEYDOWN => { if wp.0 as u16 == VK_ESCAPE.0 { hide_flyout(); } LRESULT(0) }
        _ => unsafe { DefWindowProcW(hwnd, msg, wp, lp) },
    }
}

unsafe extern "system" fn widget_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_PAINT => { paint(hwnd, |c, a, w, h| views::draw_widget(c, a, w, h)); LRESULT(0) }
        WM_ERASEBKGND => LRESULT(1),
        WM_NCHITTEST => {
            let locked = with(|a| a.s.widget_locked).unwrap_or(false);
            LRESULT(if locked { HTCLIENT as isize } else { HTCAPTION as isize })
        }
        WM_NCLBUTTONDBLCLK | WM_LBUTTONDBLCLK => { show_studio(None); LRESULT(0) }
        WM_EXITSIZEMOVE => {
            let mut r = RECT::default();
            unsafe { let _ = GetWindowRect(hwnd, &mut r); }
            with(|a| { a.s.widget_x = Some(r.left); a.s.widget_y = Some(r.top); a.save(); });
            LRESULT(0)
        }
        WM_NCRBUTTONUP | WM_RBUTTONUP => { context_menu(hwnd); LRESULT(0) }
        _ => unsafe { DefWindowProcW(hwnd, msg, wp, lp) },
    }
}

unsafe extern "system" fn banner_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_PAINT => { paint(hwnd, |c, a, w, h| views::draw_banner(c, a, w, h)); LRESULT(0) }
        WM_ERASEBKGND => LRESULT(1),
        WM_LBUTTONUP => {
            let dpi = win::dpi_for(hwnd) as f32;
            let (x, y) = (win::loword(lp.0) as f32 * 96.0 / dpi, win::hiword(lp.0) as f32 * 96.0 / dpi);
            let (rtl, has_sound) = with(|a| (a.s.lang.is_rtl(), a.banner.as_ref().map(|b| b.sound).unwrap_or(false))).unwrap_or((false, false));
            let (close, mute) = views::banner_buttons(views::BANNER_W, rtl);
            if has_sound && mute.inset(-4.0).contains(x, y) { apply(Act::BannerMute); }
            else if close.inset(-4.0).contains(x, y) { apply(Act::BannerClose); }
            else { hide_banner(); sound::stop(); }
            LRESULT(0)
        }
        WM_SETCURSOR => { unsafe { SetCursor(LoadCursorW(None, IDC_HAND).ok()); } LRESULT(1) }
        _ => unsafe { DefWindowProcW(hwnd, msg, wp, lp) },
    }
}

fn studio_hit(hwnd: HWND, lp: LPARAM) -> (Option<usize>, f32, f32) {
    let dpi = win::dpi_for(hwnd) as f32;
    let (x, y) = (win::loword(lp.0) as f32 * 96.0 / dpi, win::hiword(lp.0) as f32 * 96.0 / dpi);
    let idx = with(|a| a.ui.hits.iter().rposition(|h| h.r.contains(x, y))).flatten();
    (idx, x, y)
}

unsafe extern "system" fn studio_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_PAINT => {
            paint(hwnd, |c, a, w, h| studio::draw(c, a, w, h));
            // Keep painting at ~60 fps only while something is still moving.
            unsafe {
                if crate::anim::live() { SetTimer(Some(hwnd), T_ANIM, 15, None); } else { let _ = KillTimer(Some(hwnd), T_ANIM); }
            }
            LRESULT(0)
        }
        WM_TIMER if wp.0 == T_ANIM => { unsafe { let _ = InvalidateRect(Some(hwnd), None, false); } LRESULT(0) }
        WM_ERASEBKGND => LRESULT(1),
        WM_SIZE => { position_edit(); let _ = InvalidateRect(Some(hwnd), None, false); LRESULT(0) }
        WM_GETMINMAXINFO => {
            let dpi = win::dpi_for(hwnd);
            let mmi = unsafe { &mut *(lp.0 as *mut MINMAXINFO) };
            mmi.ptMinTrackSize = POINT { x: px(studio::MIN_W as f32, dpi), y: px(studio::MIN_H as f32, dpi) };
            LRESULT(0)
        }
        WM_DPICHANGED => {
            let r = unsafe { &*(lp.0 as *const RECT) };
            unsafe { let _ = SetWindowPos(hwnd, None, r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_NOZORDER | SWP_NOACTIVATE); }
            position_edit();
            LRESULT(0)
        }
        WM_MOUSEMOVE => {
            let (idx, _, _) = studio_hit(hwnd, lp);
            let changed = with(|a| { let c = a.ui.hover != idx; a.ui.hover = idx; c }).unwrap_or(false);
            if changed { unsafe { let _ = InvalidateRect(Some(hwnd), None, false); } }
            let mut t = TRACKMOUSEEVENT { cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: hwnd, dwHoverTime: 0 };
            unsafe { let _ = TrackMouseEvent(&mut t); }
            LRESULT(0)
        }
        WM_MOUSELEAVE => {
            with(|a| a.ui.hover = None);
            unsafe { let _ = InvalidateRect(Some(hwnd), None, false); }
            LRESULT(0)
        }
        WM_SETCURSOR => {
            let hot = with(|a| a.ui.hover.is_some()).unwrap_or(false);
            if (lp.0 & 0xFFFF) as u32 == HTCLIENT && hot {
                unsafe { SetCursor(LoadCursorW(None, IDC_HAND).ok()); }
                return LRESULT(1);
            }
            unsafe { DefWindowProcW(hwnd, msg, wp, lp) }
        }
        WM_LBUTTONUP => {
            let (idx, _, _) = studio_hit(hwnd, lp);
            if let Some(act) = idx.and_then(|i| with(|a| a.ui.hits.get(i).map(|h| h.act)).flatten()) { apply(act); }
            LRESULT(0)
        }
        WM_MOUSEWHEEL => {
            let delta = ((wp.0 >> 16) & 0xFFFF) as i16 as f32 / 120.0;
            let mut pt = POINT { x: win::loword(lp.0), y: win::hiword(lp.0) };
            unsafe { let _ = ScreenToClient(hwnd, &mut pt); }
            let dpi = win::dpi_for(hwnd) as f32;
            let mut rc = RECT::default();
            unsafe { let _ = GetClientRect(hwnd, &mut rc); }
            let rtl = with(|a| a.s.lang.is_rtl()).unwrap_or(false);
            let xd = if rtl { rc.right - pt.x } else { pt.x } as f32 * 96.0 / dpi;
            with(|a| {
                if a.ui.picker.is_some() { a.ui.picker_scroll = (a.ui.picker_scroll - delta * 56.0).max(0.0); return; }
                let i = match a.ui.tab { Tab::Month | Tab::Settings => 0, Tab::Place => if xd < 430.0 { 1 } else { 2 }, _ => return };
                a.ui.scroll[i] = (a.ui.scroll[i] - delta * 56.0).max(0.0);
            });
            unsafe { let _ = InvalidateRect(Some(hwnd), None, false); }
            LRESULT(0)
        }
        WM_COMMAND => {
            if ((wp.0 >> 16) & 0xFFFF) as u32 == 0x0300 { // EN_CHANGE
                let mut buf = [0u16; 128];
                let n = unsafe { GetWindowTextW(hw().edit, &mut buf) } as usize;
                let q = String::from_utf16_lossy(&buf[..n.min(127)]);
                with(|a| {
                    a.ui.results = catalog::search(&q).iter().filter_map(|c| crate::cities::CITIES.iter().position(|x| x.code == c.code)).collect();
                    a.ui.online = if q.trim().is_empty() { Vec::new() } else { catalog::search_world(&q) };
                    a.ui.query = q;
                    a.ui.scroll[1] = 0.0;
                });
                unsafe { let _ = InvalidateRect(Some(hwnd), None, false); }
            }
            LRESULT(0)
        }
        WM_CTLCOLOREDIT => {
            let (dark, p) = with(|a| (a.dark, crate::gfx::pal(a.dark))).unwrap_or((false, crate::gfx::pal(false)));
            let hdc = HDC(wp.0 as *mut _);
            unsafe {
                SetTextColor(hdc, colorref(p.ink));
                SetBkColor(hdc, colorref(p.field));
            }
            let key = dark as u32 + 1;
            let (k, b) = EDIT_BRUSH.with(|e| e.get());
            if k != key {
                if b != 0 { unsafe { let _ = DeleteObject(HGDIOBJ(b as *mut _)); } }
                let nb = unsafe { CreateSolidBrush(colorref(p.field)) };
                EDIT_BRUSH.with(|e| e.set((key, nb.0 as isize)));
                return LRESULT(nb.0 as isize);
            }
            LRESULT(b)
        }
        WM_KEYDOWN => {
            // 1-5 pick a tab, Ctrl+Tab cycles, Esc hides, arrows page the Month and scroll lists.
            let vk = wp.0 as u16;
            let ctrl = unsafe { GetKeyState(VK_CONTROL.0 as i32) } < 0;
            let shift = unsafe { GetKeyState(VK_SHIFT.0 as i32) } < 0;
            let tab = with(|a| a.ui.tab).unwrap_or(Tab::Today);
            let idx = Tab::ALL.iter().position(|t| *t == tab).unwrap_or(0);
            match vk {
                0x31..=0x37 => apply(Act::Tab(Tab::ALL[(vk - 0x31) as usize])),
                v if v == VK_TAB.0 && ctrl => { let n = Tab::ALL.len(); apply(Act::Tab(Tab::ALL[if shift { (idx + n - 1) % n } else { (idx + 1) % n }])) }
                v if (v == VK_LEFT.0 || v == VK_RIGHT.0) && tab == Tab::Hadith => {
                    // Forward is to the right in left-to-right languages, to the left in Arabic.
                    let fwd = (v == VK_RIGHT.0) != lang_now().is_rtl();
                    apply(Act::HadithStep(if fwd { 1 } else { -1 }))
                }
                v if (v == VK_SPACE.0 || v == VK_RETURN.0) && tab == Tab::Practice => apply(Act::Count),
                v if v == VK_ESCAPE.0 => { if with(|a| a.ui.picker.is_some()).unwrap_or(false) { apply(Act::ClosePicker) } else { hide_studio() } }
                v if v == VK_LEFT.0 && tab == Tab::Month => apply(Act::MonthStep(-1)),
                v if v == VK_RIGHT.0 && tab == Tab::Month => apply(Act::MonthStep(1)),
                v if v == VK_UP.0 || v == VK_DOWN.0 || v == VK_PRIOR.0 || v == VK_NEXT.0 => {
                    let d = match v { x if x == VK_UP.0 => -56.0, x if x == VK_DOWN.0 => 56.0, x if x == VK_PRIOR.0 => -400.0, _ => 400.0 };
                    with(|a| {
                        let i = match a.ui.tab { Tab::Month | Tab::Settings => 0, Tab::Place => 2, _ => return };
                        a.ui.scroll[i] = (a.ui.scroll[i] + d).max(0.0);
                    });
                    unsafe { let _ = InvalidateRect(Some(hwnd), None, false); }
                }
                _ => {}
            }
            LRESULT(0)
        }
        WM_CLOSE => { hide_studio(); LRESULT(0) }
        _ => unsafe { DefWindowProcW(hwnd, msg, wp, lp) },
    }
}

// ---- entry ------------------------------------------------------------------------------

unsafe extern "system" fn fg_hook(_: HWINEVENTHOOK, _: u32, _: HWND, _: i32, _: i32, _: u32, _: u32) {
    unsafe { let _ = PostMessageW(Some(hw().core), WM_FOREGROUND, WPARAM(0), LPARAM(0)); }
}

pub fn run(background: bool, first_run: bool) {
    let icon = crate::logo::hicon(32);
    create_all(icon);
    let h = hw();
    TASKBAR_CREATED.with(|t| t.set(unsafe { RegisterWindowMessageW(w!("TaskbarCreated")) }));
    tray::add(h.core, "3ibada");
    register_hotkey();
    apply_fonts();
    ensure_pictures(false);
    unsafe {
        let _ = WTSRegisterSessionNotification(h.core, 0);
        let _ = SetWinEventHook(3, 3, None, Some(fg_hook), 0, 0, 0); // EVENT_SYSTEM_FOREGROUND, out-of-context
    }
    with(|a| a.last_minute = a.now.abs() / 60 - 1);
    tick();
    layout_widget();
    update_tip();
    start_fetch();
    sound::prune();
    ensure_all_sounds();
    // The portable exe may have been moved since the last run: follow it.
    if !crate::package::is_packaged() {
        std::thread::spawn(|| { crate::shortcut::repair(); win::repair_autostart(); });
    }
    let tab_arg = std::env::args().find_map(|a| a.strip_prefix("--tab=").map(str::to_string)).and_then(|t| match t.as_str() {
        "today" => Some(Tab::Today), "practice" => Some(Tab::Practice), "hadith" => Some(Tab::Hadith), "month" => Some(Tab::Month), "qibla" => Some(Tab::Qibla), "place" => Some(Tab::Place), "settings" => Some(Tab::Settings), _ => None,
    });
    if std::env::args().any(|a| a == "--flyout") { show_flyout(); }
    // Preview the adhan banner (for screenshots): the next prayer, silent, mute button shown.
    if std::env::args().any(|a| a == "--banner") {
        with(|a| {
            let l = a.s.lang;
            let name = i18n::prayer(l, a.snap.next).to_string();
            a.banner = Some(Banner { sub: format!("{} {}", i18n::t(l, i18n::K::TimeFor), name), title: name, minute: a.snap.next_minute, sound: true });
        });
        show_banner();
    }
    if !background || first_run || tab_arg.is_some() { show_studio(tab_arg); }
    let picker_arg = std::env::args().find_map(|a| a.strip_prefix("--picker=").map(str::to_string));
    if let Some(p) = picker_arg {
        let k = match p.as_str() { "latin" => Picker::Latin, "picture" => Picker::Picture, "sound" => Picker::Sound, "fajr" => Picker::FajrSound, _ => Picker::Arabic };
        show_studio(Some(Tab::Settings));
        apply(Act::OpenPicker(k));
    }
    // Scroll the Settings page (for screenshots), e.g. --scroll=900.
    if let Some(v) = std::env::args().find_map(|a| a.strip_prefix("--scroll=").and_then(|v| v.parse::<f32>().ok())) {
        with(|a| a.ui.scroll[0] = v);
        redraw_all();
    }
    if std::env::args().any(|a| a == "--load-font") { show_studio(Some(Tab::Settings)); apply(Act::LoadFont); }
    win::trim_memory();
    unsafe {
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&m);
            DispatchMessageW(&m);
        }
    }
}
