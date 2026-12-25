//! Application state. Lives on the UI thread; windows read it in WM_PAINT and
//! mutate it through short borrows, never across a call that can dispatch messages.
use crate::countdown::{self, Snapshot};
use crate::model::*;
use crate::schedule::Store;
use crate::time::{Date, Now};
use crate::{settings, win};
use std::cell::RefCell;
use std::collections::HashSet;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::WM_APP;

pub const WM_FETCHED: u32 = WM_APP + 10;
pub const WM_SHOW_STUDIO: u32 = WM_APP + 11;
pub const WM_FOREGROUND: u32 = WM_APP + 12;
pub const WM_ONLINE: u32 = WM_APP + 13;

pub const WM_LOCKDONE: u32 = WM_APP + 14;
pub const WM_PICTURE: u32 = WM_APP + 15;
/// A recorded adhan finished downloading.
pub const WM_SOUND: u32 = WM_APP + 16;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Picker { Arabic, Latin, Picture, Sound, FajrSound }

pub const T_TICK: usize = 1;
pub const T_RETRY: usize = 2;
pub const T_BANNER: usize = 3;
pub const T_LAYOUT: usize = 4;
/// Studio frame timer: runs only while an animation is moving.
pub const T_ANIM: usize = 5;
/// One-shot: put the pill back above the taskbar after the taskbar took focus.
pub const T_ZORDER: usize = 6;
/// Watches an auto-hide taskbar slide in and out.
pub const T_AUTOHIDE: usize = 7;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tab { Today, Practice, Hadith, Month, Qibla, Place, Settings }

impl Tab {
    pub const ALL: [Tab; 7] = [Tab::Today, Tab::Practice, Tab::Hadith, Tab::Month, Tab::Qibla, Tab::Place, Tab::Settings];
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Act {
    Tab(Tab),
    Lang(Lang),
    Theme(Theme),
    Hour24,
    Pill,
    PillShift(i32),
    PillPlace(crate::model::PillPlace),
    PillPart(u8),
    WidgetPart(u8),
    WidgetSize(crate::model::WidgetSize),
    Widget,
    WidgetLock,
    Opacity(i32),
    Autostart,
    /// Turn the Start menu or desktop shortcut on or off.
    Shortcut(crate::shortcut::Place),
    /// The one-time offer on Today: true adds both shortcuts, false dismisses it.
    ShortcutOffer(bool),
    SoundMode(Sound),
    FajrSound(Option<Sound>),
    TestSound,
    ChooseSound,
    Reminder(i32),
    Alert(usize),
    Method(Method),
    Madhab(Madhab),
    Offset(usize, i32),
    City(usize),
    World(usize),
    SearchOnline,
    MonthStep(i32),
    Export,
    OpenStudio,
    LockToggle,
    LockPlace(LockPlace),
    LockApply,
    LockRestore,
    Ramadan,
    ImsakMin(i32),
    SuhoorMin(i32),
    Friday,
    Adhkar,
    Events,
    Hotkey,
    OpenPicker(Picker),
    ClosePicker,
    /// Index into the font list; usize::MAX = default font.
    PickFont(usize),
    /// -2 none, -1 picture of the day, else index into PICS.
    PickPicture(i32),
    LoadFont,
    PicLock,
    /// Mark or unmark one of today's prayers in the log.
    Mark(Prayer),
    /// Mark or unmark a prayer on a given day (day number, index in OBLIGATORY).
    MarkDay(i64, u8),
    Count,
    CountReset,
    /// true: 33 · 33 · 34 after-prayer sequence; false: free count in rounds of 33.
    TasbihSeq(bool),
    /// Step through the hadith collection; 0 goes back to the hadith of the day.
    HadithStep(i32),
    /// Banner buttons.
    BannerMute,
    BannerClose,
}

#[derive(Clone, Copy)]
pub struct Hit { pub r: crate::gfx::R, pub act: Act }

pub struct Ui {
    pub tab: Tab,
    pub hits: Vec<Hit>,
    pub hover: Option<usize>,
    /// [page, place-left, place-right]
    pub scroll: [f32; 3],
    pub content_h: [f32; 3],
    pub query: String,
    pub results: Vec<usize>,
    pub online: Vec<Location>,
    pub month: (i32, u8),
    pub status: String,
    pub edit: HWND,
    pub picker: Option<Picker>,
    pub font_list: Vec<String>,
    pub picker_scroll: f32,
    pub tasbih: u32,
    pub tasbih_seq: bool,
    /// Hadith being read; None follows the hadith of the day.
    pub hadith: Option<usize>,
    /// Whether the Start menu and desktop shortcuts exist; checked when the Studio opens.
    pub shortcuts: [bool; 2],
}

/// `sound`: a sound is playing for this banner, so it shows a mute button.
pub struct Banner { pub title: String, pub minute: u16, pub sub: String, pub sound: bool }

pub struct App {
    pub s: Settings,
    pub store: Store,
    pub now: Now,
    pub today: Day,
    pub tomorrow: Day,
    pub snap: Snapshot,
    pub dark: bool,
    pub taskbar_dark: bool,
    pub fetching: bool,
    pub paused: bool,
    pub fullscreen: bool,
    pub studio_visible: bool,
    pub flyout_visible: bool,
    pub banner: Option<Banner>,
    pub fired: HashSet<(i64, usize, u8)>,
    pub last_minute: i64,
    pub ui: Ui,
    pub pc_offset: Option<i32>,
    pub first_run: bool,
    pub last_lock: Option<(Date, Prayer)>,
    pub log: crate::log::Log,
}

thread_local! { static APP: RefCell<Option<App>> = const { RefCell::new(None) }; }

/// Run `f` on the app state. Returns None when the state is already borrowed
/// (a nested message arrived during a mutation); callers treat that as "skip".
pub fn with<R>(f: impl FnOnce(&mut App) -> R) -> Option<R> {
    APP.with(|a| {
        let mut g = a.try_borrow_mut().ok()?;
        g.as_mut().map(f)
    })
}

pub fn init(first_run: bool) {
    let s = settings::load();
    let pc_offset = win::pc_utc_offset_min();
    let now = win::local_now();
    let mut store = Store::new(settings::cache_dir());
    let (today, tomorrow) = days_for(&mut store, &s.location, now, pc_offset);
    let snap = countdown::evaluate(now, &today, &tomorrow);
    let dark = resolve_dark(s.theme);
    let month = (now.date.y, now.date.m);
    let app = App {
        s, store, now, today, tomorrow, snap, dark, taskbar_dark: win::taskbar_prefers_dark(), fetching: false, paused: false, fullscreen: false,
        studio_visible: false, flyout_visible: false, banner: None, fired: HashSet::new(),
        last_minute: now.abs() / 60,
        ui: Ui {
            tab: Tab::Today, hits: Vec::new(), hover: None, scroll: [0.0; 3], content_h: [0.0; 3], query: String::new(),
            results: (0..crate::cities::CITIES.len()).collect(), online: Vec::new(), month, status: String::new(), edit: HWND::default(), picker: None, font_list: Vec::new(), picker_scroll: 0.0, tasbih: 0, tasbih_seq: true, hadith: None, shortcuts: [false; 2],
        },
        pc_offset, first_run, last_lock: None, log: crate::log::Log::load(),
    };
    APP.with(|a| *a.borrow_mut() = Some(app));
}

pub fn resolve_dark(t: Theme) -> bool {
    match t { Theme::Dark => true, Theme::Light => false, Theme::System => win::system_prefers_dark() }
}

fn days_for(store: &mut Store, loc: &Location, now: Now, off: Option<i32>) -> (Day, Day) {
    let find = |store: &mut Store, d: Date| -> Day {
        let month = store.month(loc, d.y, d.m, off);
        month.into_iter().find(|x| x.date == d).unwrap_or_else(|| crate::astro::calculate_day(d, loc, off))
    };
    let today = find(store, now.date);
    let tomorrow = find(store, now.date.add(1));
    (today, tomorrow)
}

impl App {
    pub fn lang(&self) -> Lang { self.s.lang }

    /// Refresh clock-derived state. Returns true when the visible minute changed.
    pub fn recompute(&mut self) {
        let now = win::local_now();
        let day_changed = now.date != self.now.date;
        self.now = now;
        if day_changed || self.today.date != now.date {
            let (t, n) = days_for(&mut self.store, &self.s.location, now, self.pc_offset);
            self.today = t;
            self.tomorrow = n;
            self.fired.clear();
        }
        self.snap = countdown::evaluate(now, &self.today, &self.tomorrow);
    }

    pub fn reload_schedule(&mut self) {
        self.pc_offset = win::pc_utc_offset_min();
        let now = win::local_now();
        self.now = now;
        let (t, n) = days_for(&mut self.store, &self.s.location, now, self.pc_offset);
        self.today = t;
        self.tomorrow = n;
        self.snap = countdown::evaluate(now, &t, &n);
    }

    /// Months that still need a network fetch (this month, and next month when tomorrow crosses over).
    pub fn months_to_fetch(&mut self) -> Vec<(i32, u8)> {
        let loc = self.s.location.clone();
        let mut out = Vec::new();
        let (y, m) = (self.now.date.y, self.now.date.m);
        if self.store.needs_network(&loc, y, m) { out.push((y, m)); }
        let nd = self.now.date.add(7);
        if (nd.y, nd.m) != (y, m) && self.store.needs_network(&loc, nd.y, nd.m) { out.push((nd.y, nd.m)); }
        let (vy, vm) = self.ui.month;
        if (vy, vm) != (y, m) && (vy, vm) != (nd.y, nd.m) && self.store.needs_network(&loc, vy, vm) { out.push((vy, vm)); }
        out
    }

    pub fn save(&self) { settings::save(&self.s); }
}
