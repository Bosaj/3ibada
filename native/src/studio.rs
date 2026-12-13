//! The Studio window: Today, Month, Qibla, Place and Settings, drawn with the same
//! flat "departures board" language as the small surfaces. Immediate-mode: every paint
//! rebuilds the hit list, so there is no widget tree to keep in sync.
use crate::app::*;
use crate::cities::CITIES;
use crate::countdown::fmt_remaining;
use crate::gfx::*;
use crate::i18n::{self, K};
use crate::model::*;
use crate::time::{fmt_hm, Date};

pub const MIN_W: i32 = 880;
pub const MIN_H: i32 = 600;
pub const MAST_H: f32 = 64.0;
/// Height of the sky band on the Today tab (masthead included).
pub const HERO_H: f32 = MAST_H + 236.0;
/// Where the native search box sits on the Place tab (DIPs).
pub const EDIT: R = R { x: 32.0, y: 116.0, w: 372.0, h: 34.0 };

struct B<'a, 'b> {
    c: &'a Canvas<'b>,
    p: Pal,
    lang: Lang,
    rtl: bool,
    hits: Vec<Hit>,
    hover: Option<usize>,
    clip: R,
}

/// Corner radius of controls; cards use CARD_R.
const RAD: f32 = 8.0;
const CARD_R: f32 = 12.0;
/// Inner padding of a row inside a card.
const PAD: f32 = 16.0;

impl<'a, 'b> B<'a, 'b> {
    fn visible(&self, r: R) -> bool { r.bottom() > self.clip.y && r.y < self.clip.bottom() }

    /// Register a clickable region; returns whether the pointer is over it. Regions are
    /// stored in window coordinates, so mirrored (right-to-left) layouts hit-test correctly.
    fn hit(&mut self, r: R, act: Act) -> bool {
        if !self.visible(r) { return false; }
        let vis = R::new(r.x, r.y.max(self.clip.y), r.w, (r.bottom().min(self.clip.bottom()) - r.y.max(self.clip.y)).max(0.0));
        self.hits.push(Hit { r: self.c.mx(vis), act });
        self.hover == Some(self.hits.len() - 1)
    }

    /// Interface text. In Arabic, strings with Arabic letters read right to left in the
    /// Arabic face; Latin-only strings (language codes, file names) keep Segoe UI.
    fn txt(&self, s: &str, r: R, ts: Ts, c: Rgb) {
        let arabic = s.chars().any(|ch| ('\u{0600}'..='\u{06FF}').contains(&ch));
        self.c.text(s, r, ts.rtl(self.rtl && ts.font == Font::Body && arabic), c);
    }

    /// Soft tint behind a hovered row.
    fn hover_bg(&self, row: R) { self.c.round_fill(row.inset(4.0), RAD, mix(self.p.panel, self.p.accent, 0.07)); }

    /// Background of an inset control (segmented group, stepper, value field).
    fn well(&self, r: R, hot: bool) {
        self.c.round_fill(r, RAD, self.p.bg);
        self.c.round_stroke(r, RAD, if hot { self.p.accent } else { self.p.rule }, 1.0);
    }

    fn button(&mut self, r: R, label: &str, act: Act, primary: bool) {
        let hot = self.hit(r, act);
        let ink = if primary {
            self.c.round_fill(r, RAD, if hot { mix(self.p.accent, self.p.ink, 0.16) } else { self.p.accent });
            self.p.on_accent
        } else {
            self.c.round_fill(r, RAD, if hot { mix(self.p.panel, self.p.accent, 0.10) } else { self.p.panel });
            self.c.round_stroke(r, RAD, if hot { self.p.accent } else { self.p.rule }, 1.0);
            if hot { self.p.accent } else { self.p.ink }
        };
        self.txt(label, r, Ts::new(13.0).medium().center(), ink);
    }

    fn button_auto(&mut self, x_right: f32, y: f32, label: &str, act: Act, primary: bool) -> f32 {
        let w = (measure(label, Ts::new(13.0).medium()) + 32.0).max(40.0);
        self.button(R::new(x_right - w, y - 3.0, w, 36.0), label, act, primary);
        x_right - w - 8.0
    }

    /// A rounded card behind a group of rows, with hairlines between them.
    fn card(&self, x: f32, y: f32, w: f32, rows: &[f32]) -> f32 {
        let h: f32 = rows.iter().sum();
        let r = R::new(x, y, w, h);
        self.c.round_fill(r, CARD_R, self.p.panel);
        self.c.round_stroke(r, CARD_R, self.p.rule, 1.0);
        let mut yy = y;
        for rh in &rows[..rows.len().saturating_sub(1)] {
            yy += rh;
            self.c.hline(x + PAD, x + w - PAD, yy - 0.5, self.p.rule);
        }
        h
    }

    fn toggle(&mut self, row: R, label: &str, on: bool, act: Act) {
        let hot = self.hit(row, act);
        if hot { self.hover_bg(row); }
        self.txt(label, R::new(row.x + PAD, row.y, row.w - 100.0, row.h), Ts::new(14.0), self.p.ink);
        let (w, h) = (42.0, 24.0);
        let r = R::new(row.right() - w - PAD, row.y + (row.h - h) / 2.0, w, h);
        let track = if on { self.p.accent } else { mix(self.p.rule, self.p.muted, 0.35) };
        self.c.round_fill(r, h / 2.0, if hot && !on { mix(track, self.p.accent, 0.3) } else { track });
        let kx = if on { r.right() - h / 2.0 } else { r.x + h / 2.0 };
        self.c.disc(kx, r.y + h / 2.0, h / 2.0 - 3.0, if on { self.p.on_accent } else { self.p.panel });
    }

    fn seg(&mut self, row: R, label: &str, items: &[(String, Act, bool)]) {
        self.txt(label, R::new(row.x + PAD, row.y, row.w * 0.4, row.h), Ts::new(14.0), self.p.ink);
        let widths: Vec<f32> = items.iter().map(|(s, _, _)| (measure(s, Ts::new(12.5).medium()) + 24.0).max(52.0)).collect();
        let total: f32 = widths.iter().sum::<f32>() + 6.0;
        let group = R::new(row.right() - total - PAD + 4.0, row.y + (row.h - 36.0) / 2.0, total, 36.0);
        self.well(group, false);
        let mut x = group.x + 3.0;
        for ((s, act, sel), w) in items.iter().zip(widths) {
            let r = R::new(x, group.y + 3.0, w, 30.0);
            let hot = self.hit(r, *act);
            if *sel { self.c.round_fill(r, RAD - 2.0, self.p.accent); }
            else if hot { self.c.round_fill(r, RAD - 2.0, mix(self.p.bg, self.p.accent, 0.12)); }
            self.txt(s, r, Ts::new(12.5).medium().center(), if *sel { self.p.on_accent } else if hot { self.p.accent } else { self.p.ink });
            x += w;
        }
    }

    fn stepper(&mut self, row: R, label: &str, value: &str, minus: Act, plus: Act) {
        self.txt(label, R::new(row.x + PAD, row.y, row.w * 0.6, row.h), Ts::new(14.0), self.p.ink);
        // One rounded group: [−] value [+], 36 dip tall for comfortable targets.
        let y = row.y + (row.h - 36.0) / 2.0;
        let group = R::new(row.right() - PAD - 136.0, y, 136.0, 36.0);
        self.well(group, false);
        let minus_r = R::new(group.x, y, 38.0, 36.0);
        let plus_r = R::new(group.right() - 38.0, y, 38.0, 36.0);
        let val_r = R::new(minus_r.right(), y, group.w - 76.0, 36.0);
        for (r, sym, act) in [(minus_r, "−", minus), (plus_r, "+", plus)] {
            let hot = self.hit(r, act);
            if hot { self.c.round_fill(r.inset(3.0), RAD - 2.0, mix(self.p.bg, self.p.accent, 0.14)); }
            self.txt(sym, r, Ts::new(17.0).center(), if hot { self.p.accent } else { self.p.ink });
        }
        self.c.line(minus_r.right(), y + 8.0, minus_r.right(), y + 28.0, self.p.rule, 1.0);
        self.c.line(plus_r.x, y + 8.0, plus_r.x, y + 28.0, self.p.rule, 1.0);
        self.txt(value, val_r, Ts::new(14.0).display().medium().center(), self.p.ink);
    }

    /// Label at the start, current value in a field at the end; the whole row opens a picker.
    fn choice(&mut self, row: R, label: &str, value: &str, act: Act) {
        let hot = self.hit(row, act);
        if hot { self.hover_bg(row); }
        self.txt(label, R::new(row.x + PAD, row.y, row.w * 0.4, row.h), Ts::new(14.0), self.p.ink);
        let f = R::new(row.right() - PAD - 320.0, row.y + (row.h - 36.0) / 2.0, 320.0, 36.0);
        self.well(f, hot);
        self.txt(value, R::new(f.x + 14.0, f.y, f.w - 44.0, f.h), Ts::new(13.0).medium(), self.p.ink);
        // The chevron points forward in the reading direction.
        self.txt(if self.rtl { "‹" } else { "›" }, R::new(f.right() - 30.0, f.y, 20.0, f.h - 3.0), Ts::new(20.0).center(), if hot { self.p.accent } else { self.p.muted });
    }

    fn section(&self, x: f32, y: f32, w: f32, title: &str) {
        self.txt(&title.to_uppercase(), R::new(x + 4.0, y, w, 20.0), Ts::new(11.0).bold(), self.p.muted);
    }
}

pub fn draw(c: &Canvas, a: &mut App, w: f32, h: f32) {
    let lang = a.s.lang;
    let mut b = B { c, p: pal(a.dark), lang, rtl: lang.is_rtl(), hits: Vec::new(), hover: a.ui.hover, clip: R::new(0.0, MAST_H, w, h - MAST_H) };
    c.clear(b.p.bg);
    // Right-to-left languages get the whole window mirrored, not just their text.
    if b.rtl { c.set_mirror(w); }
    let tab = a.ui.tab;
    // The sky band: the whole hero on Today, the masthead elsewhere.
    let band_h = if tab == Tab::Today { HERO_H } else { MAST_H };
    let pic = crate::pictures::chosen(&a.s.picture, a.today.date.days()).filter(|p| crate::pictures::ready(p));
    match pic {
        Some(p) if tab == Tab::Today => crate::views::band_photo(c, a, R::new(0.0, 0.0, w, band_h), p),
        _ => crate::views::band(c, a, R::new(0.0, 0.0, w, band_h), R::new(w * 0.52, 0.0, w * 0.48, band_h)),
    }
    match tab {
        Tab::Today => today(&mut b, a, w, h),
        Tab::Month => month(&mut b, a, w, h),
        Tab::Qibla => qibla(&mut b, a, w, h),
        Tab::Place => place(&mut b, a, w, h),
        Tab::Settings => settings(&mut b, a, w, h),
    }
    masthead(&mut b, a, w);
    if let Some(kind) = a.ui.picker { picker(&mut b, a, w, h, kind); }
    c.set_mirror(0.0);
    a.ui.hits = b.hits;
}

fn masthead(b: &mut B, a: &App, w: f32) {
    use crate::views::{BAND_INK, SAFFRON};
    let c = b.c;
    // Mark: khatam outline with the centre point, then the bilingual wordmark.
    c.khatam_outline(40.0, MAST_H / 2.0, 14.0, SAFFRON, 1.0, 2.0);
    c.disc(40.0, MAST_H / 2.0, 3.0, SAFFRON);
    c.text("3ibada", R::new(64.0, 0.0, 90.0, MAST_H), Ts::new(25.0).bold().serif(), BAND_INK);
    c.text_a("عبادة", R::new(136.0, -6.0, 60.0, MAST_H), Ts::new(28.0).callig().center().rtl(true), BAND_INK, 0.85);
    b.clip = R::new(0.0, 0.0, w, MAST_H);
    let mut x = 236.0;
    for t in Tab::ALL {
        let label = match t { Tab::Today => K::Today, Tab::Month => K::Month, Tab::Qibla => K::Qibla, Tab::Place => K::Place, Tab::Settings => K::Settings };
        let s = i18n::t(b.lang, label);
        let tw = measure(s, Ts::new(14.0).medium()) + 28.0;
        let r = R::new(x, 0.0, tw, MAST_H);
        let hot = b.hit(r, Act::Tab(t));
        let active = a.ui.tab == t;
        let alpha = if active { 1.0 } else if hot { 0.95 } else { 0.62 };
        c.text_a(s, r, Ts::new(14.0).medium().center().rtl(b.rtl), BAND_INK, alpha);
        if active { c.round_fill(R::new(x + 14.0, MAST_H - 5.0, tw - 28.0, 3.0), 1.5, SAFFRON); }
        x += tw;
    }
    let city = a.s.location.display(b.lang);
    let sub = a.today.hijri.format(b.lang);
    c.text(city, R::new(w - 260.0, 10.0, 228.0, 24.0), Ts::new(13.0).bold().right().rtl(b.rtl), BAND_INK);
    c.text_a(&sub, R::new(w - 260.0, 32.0, 228.0, 20.0), Ts::new(11.5).right().rtl(b.rtl), BAND_INK, 0.72);
}

// ---- Today ------------------------------------------------------------------------------

fn today(b: &mut B, a: &App, w: f32, h: f32) {
    use crate::views::{name_ts, BAND_INK, SAFFRON};
    let c = b.c;
    let rtl = b.rtl;
    let lx = 32.0;
    let lw = (w * 0.44).min(420.0);
    let top = MAST_H + 24.0;

    // Hero, on the sky band.
    c.text_a(&i18n::t(b.lang, K::Next).to_uppercase(), R::new(lx, top, lw, 18.0), Ts::new(11.0).bold().rtl(rtl), BAND_INK, 0.72);
    c.text(i18n::prayer(b.lang, a.snap.next), R::new(lx, top + 16.0, lw, 80.0), name_ts(if rtl { 44.0 } else { 58.0 }, rtl), BAND_INK);
    c.text(&fmt_hm(a.snap.next_minute, a.s.hour24), R::new(lx, top + 100.0, 170.0, 52.0), Ts::new(44.0).light().display(), SAFFRON);
    c.text(&fmt_remaining(a.snap.remaining, true), R::new(lx + 172.0, top + 110.0, lw - 172.0, 40.0), Ts::new(28.0).display().medium(), BAND_INK);
    c.text_a(&i18n::remaining_phrase(b.lang, a.snap.remaining), R::new(lx, top + 156.0, lw, 20.0), Ts::new(13.0).rtl(rtl), BAND_INK, 0.75);
    let bar = R::new(lx, top + 190.0, lw, 3.0);
    c.fill_a(bar, BAND_INK, 0.25);
    c.fill(R::new(bar.x, bar.y, bar.w * a.snap.progress as f32, 3.0), SAFFRON);
    crate::views::day_arc(c, a, R::new(w * 0.52, MAST_H + 26.0, w * 0.48 - 40.0, 190.0));

    // Six tiles under the band.
    let ty = HERO_H + 22.0;
    let gap = 10.0;
    let tw = (w - 64.0 - 5.0 * gap) / 6.0;
    let th = 96.0;
    let now_min = (a.now.secs / 60) as u16;
    for (i, p) in Prayer::ALL.iter().enumerate() {
        let r = R::new(32.0 + i as f32 * (tw + gap), ty, tw, th);
        // After Isha the next prayer is tomorrow's Fajr: highlight it with its own time.
        let is_next = a.snap.next == *p;
        let t = if is_next { a.snap.next_minute } else { a.today.time(*p) };
        let dim = *p == Prayer::Chorouq || (!is_next && t <= now_min);
        c.round_fill(r, CARD_R, b.p.panel);
        c.round_stroke(r, CARD_R, if is_next { b.p.now } else { b.p.rule }, if is_next { 1.5 } else { 1.0 });
        if is_next { c.round_fill(R::new(r.x + 14.0, r.y + 10.0, 22.0, 4.0), 2.0, b.p.now); }
        let ink = if dim { b.p.muted } else { b.p.ink };
        c.text(i18n::prayer(b.lang, *p), R::new(r.x + 14.0, r.y + 16.0, r.w - 28.0, 28.0), name_ts(16.0, rtl), ink);
        let tts = if is_next { Ts::new(30.0).display().bold() } else { Ts::new(28.0).display().medium() };
        c.text(&fmt_hm(t, a.s.hour24), R::new(r.x + 14.0, r.y + 48.0, r.w - 28.0, 40.0), tts, if is_next { b.p.accent } else { ink });
    }

    // Two cards: next event, then Ramadan or a Qibla glance.
    let cy = ty + th + 18.0;
    let cw = (w - 64.0 - gap) / 2.0;
    let ch = (h - cy - 52.0).clamp(64.0, 96.0);
    let card = |x: f32| { let r = R::new(x, cy, cw, ch); c.round_fill(r, CARD_R, b.p.panel); c.round_stroke(r, CARD_R, b.p.rule, 1.0); r };
    let r1 = card(32.0);
    if let Some((e, n)) = crate::events::next_event(&a.today) {
        b.txt(&i18n::t(b.lang, K::NextEvent).to_uppercase(), R::new(r1.x + 16.0, r1.y + 12.0, r1.w - 32.0, 18.0), Ts::new(11.0).bold(), b.p.muted);
        let when = match n {
            0 => i18n::t(b.lang, K::Today2).to_string(),
            1 => i18n::t(b.lang, K::Tomorrow).to_string(),
            _ => format!("{} {} {}", i18n::t(b.lang, K::In), n, i18n::t(b.lang, K::Days)),
        };
        c.text(crate::events::name(b.lang, e), R::new(r1.x + 16.0, r1.y + 32.0, r1.w * 0.64, 40.0), name_ts(20.0, rtl), b.p.ink);
        b.txt(&when, R::new(r1.x + r1.w * 0.6, r1.y + 32.0, r1.w * 0.4 - 16.0, 40.0), Ts::new(14.0).medium().right(), b.p.accent);
    }
    let r2 = card(32.0 + cw + gap);
    let ramadan = if a.s.ramadan_mode { crate::events::ramadan_day(&a.today) } else { None };
    if let Some(rd) = ramadan {
        b.txt(&format!("{} · {} {}", i18n::t(b.lang, K::Ramadan).to_uppercase(), i18n::t(b.lang, K::RamadanDay), rd), R::new(r2.x + 16.0, r2.y + 12.0, r2.w - 32.0, 18.0), Ts::new(11.0).bold(), b.p.now);
        let half = (r2.w - 32.0) / 2.0;
        let ims = crate::events::imsak(&a.today, &a.s);
        b.txt(i18n::t(b.lang, K::Imsak), R::new(r2.x + 16.0, r2.y + 34.0, half, 18.0), Ts::new(12.0), b.p.muted);
        b.txt(i18n::t(b.lang, K::Iftar), R::new(r2.x + 16.0 + half, r2.y + 34.0, half, 18.0), Ts::new(12.0), b.p.muted);
        c.text(&fmt_hm(ims, a.s.hour24), R::new(r2.x + 16.0, r2.y + 50.0, half, 34.0), Ts::new(26.0).display().medium(), b.p.ink);
        c.text(&fmt_hm(a.today.time(Prayer::Maghrib), a.s.hour24), R::new(r2.x + 16.0 + half, r2.y + 50.0, half, 34.0), Ts::new(26.0).display().medium(), b.p.accent);
    } else {
        let q = crate::qibla::compute(a.s.location.lat, a.s.location.lon);
        b.txt(&i18n::t(b.lang, K::Qibla).to_uppercase(), R::new(r2.x + 16.0, r2.y + 12.0, r2.w - 32.0, 18.0), Ts::new(11.0).bold(), b.p.muted);
        c.text(&format!("{:.1}° {}", q.bearing, q.cardinal), R::new(r2.x + 16.0, r2.y + 32.0, r2.w * 0.6, 40.0), Ts::new(28.0).display().medium(), b.p.ink);
        c.text(&format!("{} km", group(q.distance_km as i64)), R::new(r2.x + r2.w * 0.55, r2.y + 32.0, r2.w * 0.45 - 16.0, 40.0), Ts::new(14.0).display().right(), b.p.muted);
        let hit = b.hit(r2, Act::Tab(Tab::Qibla));
        if hit { c.round_stroke(r2, CARD_R, b.p.accent, 1.5); }
    }

    let src = if a.fetching { i18n::t(b.lang, K::Syncing).to_string() } else { i18n::source(b.lang, a.today.source).to_string() };
    b.txt(&src, R::new(32.0, h - 36.0, w * 0.6, 22.0), Ts::new(12.0), b.p.muted);
    b.txt(i18n::t(b.lang, K::Eco), R::new(w * 0.5, h - 36.0, w * 0.5 - 32.0, 22.0), Ts::new(11.0).right(), b.p.muted);
}

// ---- Month ------------------------------------------------------------------------------

fn month(b: &mut B, a: &mut App, w: f32, h: f32) {
    let (y, m) = a.ui.month;
    let top = MAST_H + 20.0;
    let title = format!("{} {}", i18n::month_name(b.lang, m), y);
    b.txt(&title, R::new(32.0, top, 360.0, 40.0), Ts::new(26.0).bold().display(), b.p.ink);
    let mut x = w - 32.0;
    x = b.button_auto(x, top + 5.0, i18n::t(b.lang, K::Export), Act::Export, false);
    // Arrows point the way the calendar runs in the reading direction.
    let (next, prev) = if b.rtl { ("‹", "›") } else { ("›", "‹") };
    x = b.button_auto(x, top + 5.0, next, Act::MonthStep(1), false);
    let _ = b.button_auto(x, top + 5.0, prev, Act::MonthStep(-1), false);
    if !a.ui.status.is_empty() {
        b.txt(&a.ui.status.clone(), R::new(32.0, top + 42.0, w - 64.0, 20.0), Ts::new(11.5), b.p.muted);
    }

    let table_x = 32.0;
    let table_w = w - 64.0;
    let head_y = top + 66.0;
    let date_w = 110.0;
    let hij_w = 180.0;
    let col_w = (table_w - date_w - hij_w) / 6.0;
    let c = b.c;
    c.hline(table_x, table_x + table_w, head_y + 0.5, b.p.ink);
    b.txt(i18n::t(b.lang, K::Hijri), R::new(table_x + date_w + 12.0, head_y, hij_w, 28.0), Ts::new(12.0).bold(), b.p.muted);
    for (i, p) in Prayer::ALL.iter().enumerate() {
        b.txt(i18n::prayer(b.lang, *p), R::new(table_x + date_w + hij_w + i as f32 * col_w, head_y, col_w, 28.0), Ts::new(12.0).bold().right(), b.p.muted);
    }
    let body = R::new(0.0, head_y + 30.0, w, h - head_y - 30.0);
    let days = a.store.month(&a.s.location, y, m, a.pc_offset);
    let row_h = 30.0;
    let total = days.len() as f32 * row_h;
    a.ui.content_h[0] = total;
    let max_scroll = (total - body.h + 12.0).max(0.0);
    a.ui.scroll[0] = a.ui.scroll[0].clamp(0.0, max_scroll);
    c.clip(body);
    for (i, d) in days.iter().enumerate() {
        let ry = body.y + i as f32 * row_h - a.ui.scroll[0];
        if ry + row_h < body.y || ry > body.bottom() { continue; }
        let is_today = d.date == a.now.date;
        if is_today { c.round_fill(R::new(table_x, ry + 1.0, table_w, row_h - 2.0), 6.0, b.p.panel); c.round_fill(R::new(table_x + 3.0, ry + 7.0, 3.0, row_h - 14.0), 1.5, b.p.now); }
        c.hline(table_x, table_x + table_w, ry + row_h - 0.5, b.p.rule);
        let label = format!("{} {}", i18n::weekday(b.lang, d.date.weekday()), d.date.d);
        let weekend = d.date.weekday() == 4; // Friday
        b.txt(&label, R::new(table_x + 12.0, ry, date_w, row_h), Ts::new(13.0).medium(), if weekend { b.p.accent } else { b.p.ink });
        let hx = table_x + date_w;
        match crate::events::on(&d.hijri) {
            Some(e) => {
                c.fill(R::new(hx, ry + row_h / 2.0 - 3.0, 6.0, 6.0), b.p.now);
                b.txt(crate::events::name(b.lang, e), R::new(hx + 12.0, ry, hij_w - 12.0, row_h), Ts::new(12.0).medium(), b.p.ink);
            }
            None => b.txt(&format!("{} {}", d.hijri.day, d.hijri.month_name(b.lang)), R::new(hx + 12.0, ry, hij_w - 12.0, row_h), Ts::new(12.0), b.p.muted),
        }
        for (i, p) in Prayer::ALL.iter().enumerate() {
            let col = if *p == Prayer::Chorouq { b.p.muted } else { b.p.ink };
            c.text(&fmt_hm(d.time(*p), a.s.hour24), R::new(table_x + date_w + hij_w + i as f32 * col_w, ry, col_w, row_h), Ts::new(14.0).display().right(), col);
        }
    }
    c.unclip();
}

// ---- Qibla ------------------------------------------------------------------------------

fn qibla(b: &mut B, a: &App, w: f32, h: f32) {
    let c = b.c;
    let q = crate::qibla::compute(a.s.location.lat, a.s.location.lon);
    let area_h = h - MAST_H;
    let radius = (area_h / 2.0 - 40.0).clamp(90.0, 190.0);
    let (cx, cy) = (32.0 + radius + 24.0, MAST_H + area_h / 2.0);
    // The compass is a map, not text: it keeps east on the right in every language.
    let (lcx, m) = (cx, c.mirror());
    let cx = if m > 0.0 { m - cx } else { cx };
    c.set_mirror(0.0);
    c.circle(cx, cy, radius, b.p.ink, 1.5);
    c.circle(cx, cy, radius - 26.0, b.p.rule, 1.0);
    for i in 0..72 {
        let ang = (i as f32 * 5.0).to_radians();
        let len = if i % 9 == 0 { 14.0 } else if i % 3 == 0 { 8.0 } else { 4.0 };
        let (s, co) = ang.sin_cos();
        c.line(cx + (radius - len) * s, cy - (radius - len) * co, cx + radius * s, cy - radius * co, if i % 9 == 0 { b.p.ink } else { b.p.muted }, 1.0);
    }
    for (label, ang) in [("N", 0.0f32), ("E", 90.0), ("S", 180.0), ("W", 270.0)] {
        let (s, co) = ang.to_radians().sin_cos();
        let (lx, ly) = (cx + (radius + 16.0) * s, cy - (radius + 16.0) * co);
        c.text(label, R::new(lx - 12.0, ly - 10.0, 24.0, 20.0), Ts::new(12.0).bold().display().center(), if label == "N" { b.p.now } else { b.p.muted });
    }
    let (s, co) = (q.bearing as f32).to_radians().sin_cos();
    c.line(cx, cy, cx + (radius - 24.0) * s, cy - (radius - 24.0) * co, b.p.accent, 3.0);
    let (kx, ky) = (cx + (radius - 14.0) * s, cy - (radius - 14.0) * co);
    c.fill(R::new(kx - 9.0, ky - 9.0, 18.0, 18.0), b.p.now);
    c.fill(R::new(kx - 4.0, ky - 4.0, 8.0, 8.0), b.p.panel);
    c.disc(cx, cy, 5.0, b.p.ink);
    c.set_mirror(m);
    let cx = lcx;

    let rx = cx + radius + 80.0;
    let rw = (w - rx - 32.0).max(220.0);
    b.txt(&i18n::t(b.lang, K::Bearing).to_uppercase(), R::new(rx, cy - 110.0, rw, 20.0), Ts::new(11.0).bold(), b.p.muted);
    c.text(&format!("{:.1}°", q.bearing), R::new(rx, cy - 86.0, rw, 80.0), Ts::new(64.0).bold().display(), b.p.ink);
    c.text(q.cardinal, R::new(rx, cy - 6.0, rw, 34.0), Ts::new(24.0).display().medium(), b.p.accent);
    b.txt(&i18n::t(b.lang, K::Distance).to_uppercase(), R::new(rx, cy + 44.0, rw, 20.0), Ts::new(11.0).bold(), b.p.muted);
    c.text(&format!("{} km", group(q.distance_km as i64)), R::new(rx, cy + 64.0, rw, 36.0), Ts::new(24.0).display().medium(), b.p.ink);
    b.txt(a.s.location.display(b.lang), R::new(rx, cy + 104.0, rw, 22.0), Ts::new(13.0), b.p.muted);
}

fn group(n: i64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 { out.push(' '); }
        out.push(ch);
    }
    out
}

// ---- Place ------------------------------------------------------------------------------

fn place(b: &mut B, a: &mut App, w: f32, h: f32) {
    let c = b.c;
    let col_l = R::new(32.0, 0.0, 372.0, 0.0);
    let list_top = EDIT.bottom() + 12.0;
    let list = R::new(col_l.x, list_top, col_l.w, h - list_top - 12.0);
    let loc = a.s.location.clone();

    c.round_fill(EDIT, RAD, b.p.field);
    c.round_stroke(EDIT, RAD, b.p.rule, 1.0);
    // Left: results list with its own scroll.
    let mut rows: Vec<(Option<usize>, Option<usize>, bool)> = Vec::new(); // (city idx, world idx, header)
    let city_rows = a.ui.results.clone();
    let world_len = a.ui.online.len();
    let row_h = 40.0;
    let mut total = 0.0;
    if !city_rows.is_empty() { rows.push((None, None, true)); total += 28.0; }
    for i in &city_rows { rows.push((Some(*i), None, false)); total += row_h; }
    if world_len > 0 { rows.push((None, Some(usize::MAX), true)); total += 28.0; }
    for i in 0..world_len { rows.push((None, Some(i), false)); total += row_h; }
    a.ui.content_h[1] = total;
    a.ui.scroll[1] = a.ui.scroll[1].clamp(0.0, (total - list.h).max(0.0));

    let saved = b.clip;
    b.clip = list;
    c.clip(list);
    let mut y = list.y - a.ui.scroll[1];
    if rows.is_empty() { b.txt(i18n::t(b.lang, K::NoResults), R::new(list.x, list.y + 8.0, list.w, 24.0), Ts::new(13.0), b.p.muted); }
    for (ci, wi, header) in rows {
        if header {
            let label = if ci.is_none() && wi == Some(usize::MAX) { K::Worldwide } else { K::Official };
            if y + 28.0 > list.y && y < list.bottom() { b.txt(&i18n::t(b.lang, label).to_uppercase(), R::new(list.x, y, list.w, 28.0), Ts::new(11.0).bold(), b.p.muted); }
            y += 28.0;
            continue;
        }
        let r = R::new(list.x, y, list.w, row_h);
        if let Some(i) = ci {
            let city = &CITIES[i];
            let sel = loc.morocco && loc.code == city.code;
            let hot = b.hit(r, Act::City(i));
            if sel || hot { c.round_fill(r.inset(2.0), RAD, if sel { b.p.panel } else { mix(b.p.bg, b.p.accent, 0.07) }); }
            if sel { c.round_fill(R::new(r.x + 4.0, r.y + 10.0, 3.0, r.h - 20.0), 1.5, b.p.now); }
            let primary = if b.rtl { city.ar } else { city.name };
            b.txt(primary, R::new(r.x + 12.0, r.y, r.w * 0.55, r.h), Ts::new(14.0).medium(), b.p.ink);
            c.text(city.region, R::new(r.x + r.w * 0.5, r.y, r.w * 0.5 - 8.0, r.h), Ts::new(11.0).right(), b.p.muted);
        } else if let Some(i) = wi {
            let item = &a.ui.online[i];
            let sel = !loc.morocco && (loc.lat - item.lat).abs() < 0.01 && (loc.lon - item.lon).abs() < 0.01;
            let hot = b.hit(r, Act::World(i));
            if sel || hot { c.round_fill(r.inset(2.0), RAD, if sel { b.p.panel } else { mix(b.p.bg, b.p.accent, 0.07) }); }
            if sel { c.round_fill(R::new(r.x + 4.0, r.y + 10.0, 3.0, r.h - 20.0), 1.5, b.p.now); }
            b.txt(item.display(b.lang), R::new(r.x + 12.0, r.y, r.w * 0.55, r.h), Ts::new(14.0).medium(), b.p.ink);
            c.text(&item.country, R::new(r.x + r.w * 0.5, r.y, r.w * 0.5 - 8.0, r.h), Ts::new(11.0).right(), b.p.muted);
        }
        c.hline(r.x, r.right(), r.bottom() - 0.5, b.p.rule);
        y += row_h;
    }
    c.unclip();
    b.clip = saved;
    b.button_auto(col_l.right(), MAST_H + 18.0, i18n::t(b.lang, K::SearchOnline), Act::SearchOnline, false);
    b.txt(i18n::t(b.lang, K::SearchHint), R::new(32.0, MAST_H + 18.0, 220.0, 30.0), Ts::new(11.5), b.p.muted);

    // Right: the chosen place, method, school, offsets.
    let rx = 448.0;
    let rw = (w - rx - 32.0).max(300.0);
    let pane = R::new(rx, MAST_H, rw + 32.0, h - MAST_H);
    b.clip = pane;
    c.clip(pane);
    let mut y = MAST_H + 24.0 - a.ui.scroll[2];
    let top_y = y;
    b.txt(&loc.display(b.lang).to_string(), R::new(rx, y, rw, 40.0), Ts::new(28.0).bold().display(), b.p.ink);
    y += 42.0;
    let coords = format!("{:.4}°, {:.4}°   {}", loc.lat, loc.lon, if loc.morocco { format!("Habous #{}", loc.code) } else { loc.country.clone() });
    c.text(&coords, R::new(rx, y, rw, 22.0), Ts::new(12.0).display(), b.p.muted);
    y += 36.0;

    if loc.morocco {
        b.txt(i18n::source(b.lang, Source::Habous), R::new(rx, y, rw, 24.0), Ts::new(13.0).medium(), b.p.accent);
        y += 40.0;
    } else {
        b.section(rx, y, rw, i18n::t(b.lang, K::Method));
        y += 30.0;
        for m in Method::ALL {
            let r = R::new(rx, y, rw, 26.0);
            let sel = loc.method == m;
            let hot = b.hit(r, Act::Method(m));
            if sel || hot { c.round_fill(r.inset(2.0), RAD, if sel { b.p.panel } else { mix(b.p.bg, b.p.accent, 0.07) }); }
            if sel { c.round_fill(R::new(r.x + 4.0, r.y + 6.0, 3.0, r.h - 12.0), 1.5, b.p.now); }
            c.text(m.label(), R::new(r.x + 12.0, r.y, r.w - 12.0, r.h), Ts::new(13.0).medium(), if sel { b.p.ink } else { b.p.muted });
            y += 26.0;
        }
        y += 14.0;
    }
    let end = y + b.card(rx, y, rw, &[52.0]);
    b.seg(R::new(rx, y, rw, 52.0), i18n::t(b.lang, K::AsrSchool), &[
        (i18n::t(b.lang, K::AsrStandard).to_string(), Act::Asr(false), !loc.asr_hanafi),
        (i18n::t(b.lang, K::AsrHanafi).to_string(), Act::Asr(true), loc.asr_hanafi),
    ]);
    y = end + 26.0;
    b.section(rx, y, rw, i18n::t(b.lang, K::Offsets));
    y += 24.0;
    let _ = b.card(rx, y, rw, &[46.0; 6]);
    for (i, p) in Prayer::ALL.iter().enumerate() {
        let v = loc.offsets[i];
        b.stepper(R::new(rx, y, rw, 46.0), i18n::prayer(b.lang, *p), &format!("{:+}", v), Act::Offset(i, -1), Act::Offset(i, 1));
        y += 46.0;
    }
    y += 24.0;
    a.ui.content_h[2] = y - top_y;
    c.unclip();
    a.ui.scroll[2] = a.ui.scroll[2].clamp(0.0, (a.ui.content_h[2] - pane.h + 48.0).max(0.0));
}

// ---- Picker (fonts, pictures) -------------------------------------------------------------

fn picker(b: &mut B, a: &mut App, w: f32, h: f32, kind: Picker) {
    let c = b.c;
    let area = R::new(0.0, MAST_H, w, h - MAST_H);
    c.fill(area, b.p.bg);
    let title = match kind { Picker::Arabic => K::ArabicFont, Picker::Latin => K::LatinFont, Picker::Picture => K::Picture };
    b.clip = area;
    b.txt(i18n::t(b.lang, title), R::new(32.0, MAST_H + 14.0, w - 200.0, 36.0), Ts::new(22.0).bold().serif(), b.p.ink);
    let _ = b.button_auto(w - 32.0, MAST_H + 16.0, i18n::t(b.lang, K::Close), Act::ClosePicker, true);
    let list = R::new(32.0, MAST_H + 64.0, w - 64.0, h - MAST_H - 76.0);
    c.hline(list.x, list.right(), list.y - 0.5, b.p.ink);
    let row_h = if kind == Picker::Picture { 88.0 } else { 52.0 };
    let n = if kind == Picker::Picture { crate::pictures::PICS.len() + 2 } else { a.ui.font_list.len() + 1 };
    a.ui.picker_scroll = a.ui.picker_scroll.clamp(0.0, (n as f32 * row_h - list.h).max(0.0));
    b.clip = list;
    c.clip(list);
    let sample_ar = "الله أكبر · حيّ على الصلاة · ١٤٤٨";
    let sample_la = "Fajr 05:43 · Dhuhr · Asr · Maghrib · Isha";
    for i in 0..n {
        let y = list.y + i as f32 * row_h - a.ui.picker_scroll;
        if y + row_h < list.y || y > list.bottom() { continue; }
        let r = R::new(list.x, y, list.w, row_h);
        let (act, selected) = match kind {
            Picker::Picture => {
                let v = i as i32 - 2;
                let sel = match v { -2 => a.s.picture == "none", -1 => a.s.picture == "daily", k => a.s.picture == crate::pictures::PICS[k as usize].id };
                (Act::PickPicture(v), sel)
            }
            _ => {
                let cur = if kind == Picker::Arabic { &a.s.arabic_font } else { &a.s.latin_font };
                let sel = if i == 0 { cur.is_empty() } else { *cur == a.ui.font_list[i - 1] };
                (Act::PickFont(if i == 0 { usize::MAX } else { i - 1 }), sel)
            }
        };
        let hot = b.hit(r, act);
        if selected || hot { c.round_fill(r.inset(3.0), CARD_R, if selected { b.p.panel } else { mix(b.p.bg, b.p.accent, 0.07) }); }
        if selected { c.round_fill(R::new(r.x + 6.0, r.y + 14.0, 3.0, r.h - 28.0), 1.5, b.p.now); }
        c.hline(r.x, r.right(), r.bottom() - 0.5, b.p.rule);
        match kind {
            Picker::Picture => {
                let thumb = R::new(r.x + 16.0, r.y + 10.0, 120.0, r.h - 20.0);
                let (title, sub) = match i {
                    0 => (i18n::t(b.lang, K::NoPicture).to_string(), String::new()),
                    1 => (i18n::t(b.lang, K::DailyPicture).to_string(), String::new()),
                    k => { let p = &crate::pictures::PICS[k - 2]; (format!("{} · {}", crate::pictures::name(p, b.lang), p.place), crate::pictures::credit(p)) }
                };
                if i >= 2 {
                    let p = &crate::pictures::PICS[i - 2];
                    if !c.photo(&crate::pictures::path(p), thumb, 1.0) { c.fill(thumb, b.p.field); c.text("…", thumb, Ts::new(16.0).center(), b.p.muted); }
                } else {
                    c.fill(thumb, crate::views::sky(a));
                    c.zellige(thumb, 22.0, crate::views::BAND_INK, 0.2, 1.0);
                }
                b.txt(&title, R::new(thumb.right() + 16.0, r.y + 14.0, r.w - 170.0, 30.0), Ts::new(16.0).medium(), b.p.ink);
                c.text(&sub, R::new(thumb.right() + 16.0, r.y + 44.0, r.w - 170.0, 22.0), Ts::new(11.5), b.p.muted);
            }
            _ => {
                let rtl = kind == Picker::Arabic;
                let sample = if rtl { sample_ar } else { sample_la };
                let (name, family) = if i == 0 {
                    let d = if rtl { "Bouazzi Maghribi" } else { "Sitka Banner" };
                    (format!("{} · {d}", i18n::t(b.lang, K::DefaultFont)), d.to_string())
                } else { (a.ui.font_list[i - 1].clone(), a.ui.font_list[i - 1].clone()) };
                c.text(&name, R::new(r.x + 16.0, r.y, r.w * 0.38, r.h), Ts::new(13.0).medium(), b.p.ink);
                if rtl {
                    c.text_family(sample, R::new(r.x + r.w * 0.4, r.y, r.w * 0.6 - 16.0, r.h), &family, 22.0, true, b.p.ink);
                } else {
                    c.text_family(sample, R::new(r.x + r.w * 0.4, r.y, r.w * 0.6 - 16.0, r.h), &family, 18.0, false, b.p.ink);
                }
            }
        }
    }
    c.unclip();
}

// ---- Settings ---------------------------------------------------------------------------

fn settings(b: &mut B, a: &mut App, w: f32, h: f32) {
    let s = a.s.clone();
    let colw = (w - 64.0).min(720.0);
    let x = 32.0;
    let mut y = MAST_H + 18.0 - a.ui.scroll[0];
    let top = y;
    let c = b.c;
    c.clip(b.clip);
    let rh = 52.0;
    let lg = b.lang;
    // Each group: a title, then a card holding its rows.
    let gap = 26.0;

    b.section(x, y, colw, i18n::t(lg, K::Display)); y += 24.0;
    let end = y + b.card(x, y, colw, &[rh, rh, rh]);
    b.seg(R::new(x, y, colw, rh), i18n::t(lg, K::Language), &[
        ("EN".into(), Act::Lang(Lang::En), s.lang == Lang::En),
        ("FR".into(), Act::Lang(Lang::Fr), s.lang == Lang::Fr),
        ("عربي".into(), Act::Lang(Lang::Ar), s.lang == Lang::Ar),
        ("ES".into(), Act::Lang(Lang::Es), s.lang == Lang::Es),
        ("DE".into(), Act::Lang(Lang::De), s.lang == Lang::De),
        ("NL".into(), Act::Lang(Lang::Nl), s.lang == Lang::Nl),
        ("TR".into(), Act::Lang(Lang::Tr), s.lang == Lang::Tr),
        ("ID".into(), Act::Lang(Lang::Id), s.lang == Lang::Id),
    ]); y += rh;
    b.seg(R::new(x, y, colw, rh), i18n::t(lg, K::Theme), &[
        (i18n::t(lg, K::ThemeSystem).into(), Act::Theme(Theme::System), s.theme == Theme::System),
        (i18n::t(lg, K::ThemeLight).into(), Act::Theme(Theme::Light), s.theme == Theme::Light),
        (i18n::t(lg, K::ThemeDark).into(), Act::Theme(Theme::Dark), s.theme == Theme::Dark),
    ]); y += rh;
    b.toggle(R::new(x, y, colw, rh), i18n::t(lg, K::Hour24), s.hour24, Act::Hour24);
    y = end + gap;

    b.section(x, y, colw, i18n::t(lg, K::Pill)); y += 24.0;
    let end = y + b.card(x, y, colw, &[rh, rh]);
    b.toggle(R::new(x, y, colw, rh), i18n::t(lg, K::Pill), s.pill_enabled, Act::Pill); y += rh;
    b.stepper(R::new(x, y, colw, rh), i18n::t(lg, K::PillShift), &format!("{} px", s.pill_offset), Act::PillShift(-8), Act::PillShift(8));
    y = end + gap;

    b.section(x, y, colw, i18n::t(lg, K::Widget)); y += 24.0;
    let end = y + b.card(x, y, colw, &[rh, rh, rh]);
    b.toggle(R::new(x, y, colw, rh), i18n::t(lg, K::Widget), s.widget_enabled, Act::Widget); y += rh;
    b.toggle(R::new(x, y, colw, rh), i18n::t(lg, K::WidgetLock), s.widget_locked, Act::WidgetLock); y += rh;
    b.stepper(R::new(x, y, colw, rh), i18n::t(lg, K::WidgetOpacity), &format!("{}%", s.widget_opacity), Act::Opacity(-5), Act::Opacity(5));
    y = end + gap;

    b.section(x, y, colw, i18n::t(lg, K::Notifications)); y += 24.0;
    let alerts_h = 88.0;
    let end = y + b.card(x, y, colw, &[rh, rh, rh, alerts_h]);
    b.seg(R::new(x, y, colw, rh), i18n::t(lg, K::Sound), &[
        (i18n::t(lg, K::SoundMelodic).into(), Act::SoundMode(Sound::Melodic), s.sound == Sound::Melodic),
        (i18n::t(lg, K::SoundChime).into(), Act::SoundMode(Sound::Chime), s.sound == Sound::Chime),
        (i18n::t(lg, K::SoundCustom).into(), Act::SoundMode(Sound::Custom), s.sound == Sound::Custom),
        (i18n::t(lg, K::SoundSilent).into(), Act::SoundMode(Sound::Silent), s.sound == Sound::Silent),
    ]); y += rh;
    let mut bx = x + colw - PAD;
    bx = b.button_auto(bx, y + 11.0, i18n::t(lg, K::Test), Act::TestSound, false);
    if s.sound == Sound::Custom {
        bx = b.button_auto(bx, y + 11.0, i18n::t(lg, K::Choose), Act::ChooseSound, false);
        let file = s.custom_sound.as_deref().map(|p| p.rsplit('\\').next().unwrap_or(p)).unwrap_or(i18n::t(lg, K::FileNone));
        b.txt(file, R::new(x + PAD, y, (bx - x - PAD * 2.0).max(40.0), rh), Ts::new(12.0), b.p.muted);
    }
    y += rh;
    b.stepper(R::new(x, y, colw, rh), i18n::t(lg, K::Reminder), &format!("{}", s.reminder_min), Act::Reminder(-5), Act::Reminder(5)); y += rh;
    b.txt(i18n::t(lg, K::Alerts), R::new(x + PAD, y + 6.0, 240.0, 30.0), Ts::new(14.0), b.p.ink);
    let chips_w = colw - PAD * 2.0;
    let chip_w = chips_w / 6.0;
    for (i, p) in Prayer::ALL.iter().enumerate() {
        let r = R::new(x + PAD + i as f32 * chip_w, y + 42.0, chip_w - 8.0, 32.0);
        let on = s.alerts[i];
        let hot = b.hit(r, Act::Alert(i));
        if on { c.round_fill(r, 16.0, b.p.accent); }
        else {
            c.round_fill(r, 16.0, if hot { mix(b.p.bg, b.p.accent, 0.12) } else { b.p.bg });
            c.round_stroke(r, 16.0, if hot { b.p.accent } else { b.p.rule }, 1.0);
        }
        b.txt(i18n::prayer(lg, *p), r, Ts::new(12.0).medium().center(), if on { b.p.on_accent } else if hot { b.p.accent } else { b.p.muted });
    }
    y = end + gap;

    b.section(x, y, colw, i18n::t(lg, K::Appearance)); y += 24.0;
    let end = y + b.card(x, y, colw, &[rh, rh, rh, rh, rh]);
    let def = i18n::t(lg, K::DefaultFont);
    let ar = if s.arabic_font.is_empty() { format!("{def} · Bouazzi Maghribi") } else { s.arabic_font.clone() };
    let la = if s.latin_font.is_empty() { format!("{def} · Sitka Banner") } else { s.latin_font.clone() };
    b.choice(R::new(x, y, colw, rh), i18n::t(lg, K::ArabicFont), &ar, Act::OpenPicker(Picker::Arabic)); y += rh;
    b.choice(R::new(x, y, colw, rh), i18n::t(lg, K::LatinFont), &la, Act::OpenPicker(Picker::Latin)); y += rh;
    let _ = b.button_auto(x + colw - PAD, y + 11.0, i18n::t(lg, K::LoadFont), Act::LoadFont, false); y += rh;
    let pic_label = match s.picture.as_str() {
        "none" | "" => i18n::t(lg, K::NoPicture).to_string(),
        "daily" => i18n::t(lg, K::DailyPicture).to_string(),
        id => crate::pictures::PICS.iter().find(|p| p.id == id).map(|p| crate::pictures::name(p, lg).to_string()).unwrap_or_default(),
    };
    b.choice(R::new(x, y, colw, rh), i18n::t(lg, K::Picture), &pic_label, Act::OpenPicker(Picker::Picture)); y += rh;
    b.toggle(R::new(x, y, colw, rh), i18n::t(lg, K::PicLock), s.picture_on_lock, Act::PicLock);
    y = end + gap;

    b.section(x, y, colw, i18n::t(lg, K::Reminders)); y += 24.0;
    let n = if s.ramadan_mode { 7 } else { 5 };
    let end = y + b.card(x, y, colw, &vec![rh; n]);
    b.toggle(R::new(x, y, colw, rh), i18n::t(lg, K::RamadanMode), s.ramadan_mode, Act::Ramadan); y += rh;
    if s.ramadan_mode {
        b.stepper(R::new(x, y, colw, rh), i18n::t(lg, K::ImsakMin), &format!("{}", s.imsak_min), Act::ImsakMin(-5), Act::ImsakMin(5)); y += rh;
        b.stepper(R::new(x, y, colw, rh), i18n::t(lg, K::SuhoorMin), &format!("{}", s.suhoor_min), Act::SuhoorMin(-15), Act::SuhoorMin(15)); y += rh;
    }
    b.toggle(R::new(x, y, colw, rh), i18n::t(lg, K::FridayRem), s.friday_reminders, Act::Friday); y += rh;
    b.toggle(R::new(x, y, colw, rh), i18n::t(lg, K::AdhkarRem), s.adhkar_reminders, Act::Adhkar); y += rh;
    b.toggle(R::new(x, y, colw, rh), i18n::t(lg, K::EventRem), s.event_reminders, Act::Events); y += rh;
    b.toggle(R::new(x, y, colw, rh), i18n::t(lg, K::Hotkey), s.hotkey, Act::Hotkey);
    y = end + gap;

    b.section(x, y, colw, i18n::t(lg, K::LockScreen)); y += 24.0;
    let note_h = if a.ui.status.is_empty() { 50.0 } else { 78.0 };
    let end = y + b.card(x, y, colw, &[rh, rh, rh, note_h]);
    b.toggle(R::new(x, y, colw, rh), i18n::t(lg, K::LockSync), s.lock_enabled, Act::LockToggle); y += rh;
    b.seg(R::new(x, y, colw, rh), i18n::t(lg, K::CardSide), &[
        (i18n::t(lg, K::LockRight).into(), Act::LockPlace(LockPlace::Right), s.lock_place == LockPlace::Right),
        (i18n::t(lg, K::LockLeft).into(), Act::LockPlace(LockPlace::Left), s.lock_place == LockPlace::Left),
    ]); y += rh;
    let mut bx = x + colw - PAD;
    bx = b.button_auto(bx, y + 11.0, i18n::t(lg, K::LockRestore), Act::LockRestore, false);
    let _ = b.button_auto(bx, y + 11.0, i18n::t(lg, K::LockApply), Act::LockApply, true);
    y += rh;
    b.txt(i18n::t(lg, K::LockNote), R::new(x + PAD, y + 8.0, colw - PAD * 2.0, 34.0), Ts::new(12.0), b.p.muted);
    if !a.ui.status.is_empty() { let st = a.ui.status.clone(); b.txt(&st, R::new(x + PAD, y + 42.0, colw - PAD * 2.0, 26.0), Ts::new(12.0).medium(), b.p.accent); }
    y = end + gap;

    b.section(x, y, colw, i18n::t(lg, K::Startup)); y += 24.0;
    let end = y + b.card(x, y, colw, &[rh]);
    b.toggle(R::new(x, y, colw, rh), i18n::t(lg, K::Autostart), s.autostart, Act::Autostart);
    y = end + 28.0;

    a.ui.content_h[0] = y - top;
    c.unclip();
    a.ui.scroll[0] = a.ui.scroll[0].clamp(0.0, (a.ui.content_h[0] - (h - MAST_H) + 32.0).max(0.0));
}

#[allow(dead_code)]
fn _unused(_: Date) {}
