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

pub const MIN_W: i32 = 960;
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
        self.c.text(s, r, self.style_for(s, ts), c);
    }

    /// The style `txt` really draws with: Arabic text in RTL gets the Arabic font, which is
    /// wider, so measure with this too.
    fn style_for(&self, s: &str, ts: Ts) -> Ts {
        let arabic = s.chars().any(|ch| ('\u{0600}'..='\u{06FF}').contains(&ch));
        ts.rtl(self.rtl && ts.font == Font::Body && arabic)
    }

    /// Hover as an eased 0..1 amount, keyed by where the control sits, so colours
    /// blend in and out instead of snapping.
    fn ease_hot(&self, tag: &str, r: R, hot: bool) -> f32 {
        crate::anim::to(crate::anim::key((tag, r.x as i32, r.y as i32, r.w as i32)), if hot { 1.0 } else { 0.0 }, 140.0)
    }

    /// Soft tint behind a hovered row, faded by t.
    fn hover_bg(&self, row: R, t: f32) {
        if t > 0.01 { self.c.round_fill_a(row.inset(4.0), RAD, mix(self.p.panel, self.p.accent, 0.07), t); }
    }

    /// Background of an inset control (segmented group, stepper, value field); t is hover.
    fn well(&self, r: R, t: f32) {
        self.c.round_fill(r, RAD, self.p.bg);
        self.c.round_stroke(r, RAD, mix(self.p.rule, self.p.accent, t), 1.0);
    }

    fn button(&mut self, r: R, label: &str, act: Act, primary: bool) {
        let hot = self.hit(r, act);
        let t = self.ease_hot("btn", r, hot);
        let ink = if primary {
            self.c.round_fill(r, RAD, mix(self.p.accent, self.p.ink, 0.16 * t));
            self.p.on_accent
        } else {
            self.c.round_fill(r, RAD, mix(self.p.panel, self.p.accent, 0.10 * t));
            self.c.round_stroke(r, RAD, mix(self.p.rule, self.p.accent, t), 1.0);
            mix(self.p.ink, self.p.accent, t)
        };
        self.txt(label, r, Ts::new(13.0).medium().center(), ink);
    }

    fn button_auto(&mut self, x_right: f32, y: f32, label: &str, act: Act, primary: bool) -> f32 {
        let w = (measure(label, self.style_for(label, Ts::new(13.0).medium())) + 32.0).max(40.0);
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
        let th = self.ease_hot("row", row, hot);
        self.hover_bg(row, th);
        self.txt(label, R::new(row.x + PAD, row.y, row.w - 100.0, row.h), Ts::new(14.0), self.p.ink);
        let (w, h) = (42.0, 24.0);
        let r = R::new(row.right() - w - PAD, row.y + (row.h - h) / 2.0, w, h);
        // The knob slides and the track fills with the accent as the switch turns on.
        let t = crate::anim::to(crate::anim::key(("toggle", label)), if on { 1.0 } else { 0.0 }, 200.0);
        let off = mix(self.p.rule, self.p.muted, 0.35);
        self.c.round_fill(r, h / 2.0, mix(mix(off, self.p.accent, 0.3 * th), self.p.accent, t));
        let kx = r.x + h / 2.0 + (r.w - h) * t;
        self.c.disc(kx, r.y + h / 2.0, h / 2.0 - 3.0, mix(self.p.panel, self.p.on_accent, t));
    }

    fn seg(&mut self, row: R, label: &str, items: &[(String, Act, bool)]) {
        self.txt(label, R::new(row.x + PAD, row.y, row.w * 0.4, row.h), Ts::new(14.0), self.p.ink);
        let widths: Vec<f32> = items.iter().map(|(s, _, _)| (measure(s, self.style_for(s, Ts::new(12.5).medium())) + 24.0).max(52.0)).collect();
        let total: f32 = widths.iter().sum::<f32>() + 6.0;
        let group = R::new(row.right() - total - PAD + 4.0, row.y + (row.h - 36.0) / 2.0, total, 36.0);
        self.well(group, 0.0);
        let mut x = group.x + 3.0;
        for (i, ((s, act, sel), w)) in items.iter().zip(widths).enumerate() {
            let r = R::new(x, group.y + 3.0, w, 30.0);
            let hot = self.hit(r, *act);
            let th = self.ease_hot("seg", r, hot);
            let t = crate::anim::to(crate::anim::key(("seg", label, i)), if *sel { 1.0 } else { 0.0 }, 180.0);
            if th > 0.01 && t < 0.99 { self.c.round_fill_a(r, RAD - 2.0, mix(self.p.bg, self.p.accent, 0.12), th * (1.0 - t)); }
            if t > 0.01 { self.c.round_fill_a(r, RAD - 2.0, self.p.accent, t); }
            self.txt(s, r, Ts::new(12.5).medium().center(), mix(mix(self.p.ink, self.p.accent, th), self.p.on_accent, t));
            x += w;
        }
    }

    /// A label over a row of on/off chips, for picking several things at once.
    fn chips(&mut self, id: &str, row: R, label: &str, items: &[(String, Act, bool)]) {
        self.txt(label, R::new(row.x + PAD, row.y + 6.0, row.w - 2.0 * PAD, 30.0), Ts::new(14.0), self.p.ink);
        let cw = (row.w - PAD * 2.0) / items.len().max(1) as f32;
        for (i, (s, act, on)) in items.iter().enumerate() {
            let r = R::new(row.x + PAD + i as f32 * cw, row.y + 42.0, cw - 8.0, 32.0);
            let hot = self.hit(r, *act);
            let th = self.ease_hot("chip", r, hot);
            let t = crate::anim::to(crate::anim::key(("chip", id, i)), if *on { 1.0 } else { 0.0 }, 180.0);
            self.c.round_fill(r, 16.0, mix(self.p.bg, self.p.accent, 0.12 * th));
            self.c.round_stroke(r, 16.0, mix(self.p.rule, self.p.accent, th), 1.0);
            if t > 0.01 { self.c.round_fill_a(r, 16.0, self.p.accent, t); }
            let ink = mix(mix(self.p.muted, self.p.accent, th), self.p.on_accent, t);
            let size = { let m = measure(s, Ts::new(12.0).medium()); if m > r.w - 12.0 { 12.0 * (r.w - 12.0) / m } else { 12.0 } };
            self.txt(s, r, Ts::new(size.max(9.0)).medium().center(), ink);
        }
    }

    fn stepper(&mut self, row: R, label: &str, value: &str, minus: Act, plus: Act) {
        self.txt(label, R::new(row.x + PAD, row.y, row.w * 0.6, row.h), Ts::new(14.0), self.p.ink);
        // One rounded group: [−] value [+], 36 dip tall for comfortable targets.
        let y = row.y + (row.h - 36.0) / 2.0;
        let group = R::new(row.right() - PAD - 136.0, y, 136.0, 36.0);
        self.well(group, 0.0);
        let minus_r = R::new(group.x, y, 38.0, 36.0);
        let plus_r = R::new(group.right() - 38.0, y, 38.0, 36.0);
        let val_r = R::new(minus_r.right(), y, group.w - 76.0, 36.0);
        for (r, sym, act) in [(minus_r, "−", minus), (plus_r, "+", plus)] {
            let hot = self.hit(r, act);
            let t = self.ease_hot("step", r, hot);
            if t > 0.01 { self.c.round_fill_a(r.inset(3.0), RAD - 2.0, mix(self.p.bg, self.p.accent, 0.14), t); }
            self.txt(sym, r, Ts::new(17.0).center(), mix(self.p.ink, self.p.accent, t));
        }
        self.c.line(minus_r.right(), y + 8.0, minus_r.right(), y + 28.0, self.p.rule, 1.0);
        self.c.line(plus_r.x, y + 8.0, plus_r.x, y + 28.0, self.p.rule, 1.0);
        self.txt(value, val_r, Ts::new(14.0).display().medium().center(), self.p.ink);
    }

    /// Label at the start, current value in a field at the end; the whole row opens a picker.
    fn choice(&mut self, row: R, label: &str, value: &str, act: Act) {
        let hot = self.hit(row, act);
        let th = self.ease_hot("row", row, hot);
        self.hover_bg(row, th);
        self.txt(label, R::new(row.x + PAD, row.y, row.w * 0.4, row.h), Ts::new(14.0), self.p.ink);
        let f = R::new(row.right() - PAD - 320.0, row.y + (row.h - 36.0) / 2.0, 320.0, 36.0);
        self.well(f, th);
        self.txt(value, R::new(f.x + 14.0, f.y, f.w - 44.0, f.h), Ts::new(13.0).medium(), self.p.ink);
        // The chevron points forward in the reading direction.
        self.txt(if self.rtl { "‹" } else { "›" }, R::new(f.right() - 30.0, f.y, 20.0, f.h - 3.0), Ts::new(20.0).center(), mix(self.p.muted, self.p.accent, th));
    }

    fn section(&self, x: f32, y: f32, w: f32, title: &str) {
        self.txt(&title.to_uppercase(), R::new(x + 4.0, y, w, 20.0), Ts::new(11.0).bold(), self.p.muted);
    }
}

pub fn draw(c: &Canvas, a: &mut App, w: f32, h: f32) {
    crate::anim::begin_frame();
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
    // A new tab fades in while settling 12 dips upward.
    let enter = crate::anim::pulse(crate::anim::key("tab"), 0.0);
    let layer = if enter < 1.0 { c.offset_y(12.0 * (1.0 - enter)); c.push_fade(enter) } else { None };
    match tab {
        Tab::Today => today(&mut b, a, w, h),
        Tab::Practice => practice(&mut b, a, w, h),
        Tab::Hadith => hadith(&mut b, a, w, h),
        Tab::Month => month(&mut b, a, w, h),
        Tab::Qibla => qibla(&mut b, a, w, h),
        Tab::Place => place(&mut b, a, w, h),
        Tab::Settings => settings(&mut b, a, w, h),
    }
    if layer.is_some() { c.pop_fade(); }
    c.offset_y(0.0);
    masthead(&mut b, a, w);
    if let Some(kind) = a.ui.picker { picker(&mut b, a, w, h, kind); }
    c.set_mirror(0.0);
    a.ui.hits = b.hits;
}

fn masthead(b: &mut B, a: &App, w: f32) {
    use crate::views::{BAND_INK, SAFFRON};
    let c = b.c;
    // Mark: the mishkat gate, its light rising each time the window opens; then the wordmark.
    let light = crate::anim::pulse(crate::anim::key("open"), 120.0);
    crate::logo::draw(c, 14.0, 10.0, 44.0, SAFFRON, light);
    c.text("3ibada", R::new(64.0, 0.0, 90.0, MAST_H), Ts::new(25.0).bold().serif(), BAND_INK);
    c.text_a("عبادة", R::new(136.0, -6.0, 60.0, MAST_H), Ts::new(28.0).callig().center().rtl(true), BAND_INK, 0.85);
    b.clip = R::new(0.0, 0.0, w, MAST_H);
    let mut x = 228.0;
    let mut under = (0.0, 0.0);
    let labels: Vec<&str> = Tab::ALL.iter().map(|t| i18n::t(b.lang, match t {
        Tab::Today => K::Today, Tab::Practice => K::Practice, Tab::Hadith => K::Hadith, Tab::Month => K::Month,
        Tab::Qibla => K::Qibla, Tab::Place => K::Place, Tab::Settings => K::Settings,
    })).collect();
    // Seven tabs share the space between the wordmark and the city; long languages
    // tighten the padding first, then the type.
    let avail = w - 240.0 - x;
    let n = labels.len() as f32;
    let text_w = |size: f32| labels.iter().map(|s| measure(s, Ts::new(size).medium())).sum::<f32>();
    let mut size = 14.0;
    let mut pad = 26.0;
    if text_w(size) + pad * n > avail { pad = ((avail - text_w(size)) / n).max(12.0); }
    if text_w(size) + pad * n > avail { size = 13.0; pad = ((avail - text_w(size)) / n).clamp(10.0, 26.0); }
    for (i, (t, s)) in Tab::ALL.into_iter().zip(labels).enumerate() {
        let tw = measure(s, Ts::new(size).medium()) + pad;
        let r = R::new(x, 0.0, tw, MAST_H);
        let hot = b.hit(r, Act::Tab(t));
        let active = a.ui.tab == t;
        let alpha = crate::anim::to(crate::anim::key(("tab", i)), if active { 1.0 } else if hot { 0.95 } else { 0.62 }, 160.0);
        c.text_a(s, r, Ts::new(size).medium().center().rtl(b.rtl), BAND_INK, alpha);
        if active { under = (x + pad / 2.0, tw - pad); }
        x += tw;
    }
    // The saffron underline glides from the old tab to the new one.
    let ux = crate::anim::to(crate::anim::key("under-x"), under.0, 260.0);
    let uw = crate::anim::to(crate::anim::key("under-w"), under.1, 260.0);
    c.round_fill(R::new(ux, MAST_H - 5.0, uw, 3.0), 1.5, SAFFRON);
    // City and Hijri date take what the tabs leave, up to 200 dips; a long name shrinks,
    // then ends in an ellipsis, instead of running over the tabs.
    let left = (x + 12.0).max(w - 232.0);
    let cw = (w - 32.0 - left).max(40.0);
    let city = fit_line(a.s.location.display(b.lang), Ts::new(13.0).bold(), cw);
    let sub = fit_line(&a.today.hijri.format(b.lang), Ts::new(11.5), cw);
    c.text(&city.0, R::new(left, 10.0, cw, 24.0), city.1.right().rtl(b.rtl), BAND_INK);
    c.text_a(&sub.0, R::new(left, 32.0, cw, 20.0), sub.1.right().rtl(b.rtl), BAND_INK, 0.72);
}

/// One line that fits `w`: the text at its size, else down to 85% of it, else cut with an
/// ellipsis.
fn fit_line(text: &str, ts: Ts, w: f32) -> (String, Ts) {
    if measure(text, ts) <= w { return (text.to_string(), ts); }
    let small = Ts { size: ts.size * 0.85, ..ts };
    if measure(text, small) <= w { return (text.to_string(), small); }
    // Whole words first (so Arabic is not cut inside a word), then letters.
    let words: Vec<&str> = text.split(' ').collect();
    for n in (1..words.len()).rev() {
        let cut = words[..n].join(" ").trim_end_matches([',', '،', ' ']).to_string() + "…";
        if measure(&cut, small) <= w { return (cut, small); }
    }
    let chars: Vec<char> = text.chars().collect();
    for n in (1..chars.len()).rev() {
        let cut = chars[..n].iter().collect::<String>().trim_end().to_string() + "…";
        if measure(&cut, small) <= w { return (cut, small); }
    }
    ("…".into(), small)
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
    let grow = crate::anim::pulse(crate::anim::key("tab"), 60.0);
    c.fill(R::new(bar.x, bar.y, bar.w * a.snap.progress as f32 * grow, 3.0), SAFFRON);
    crate::views::day_arc(c, a, R::new(w * 0.52, MAST_H + 26.0, w * 0.48 - 40.0, 190.0));

    // Six tiles under the band.
    let ty = HERO_H + 22.0;
    let gap = 10.0;
    let tw = (w - 64.0 - 5.0 * gap) / 6.0;
    let th = 96.0;
    let now_min = (a.now.secs / 60) as u16;
    let day = a.now.date.days();
    for (i, p) in Prayer::ALL.iter().enumerate() {
        let enter = crate::anim::pulse(crate::anim::key("tab"), 40.0 * i as f32);
        let r = R::new(32.0 + i as f32 * (tw + gap), ty + 10.0 * (1.0 - enter), tw, th);
        // A prayer whose time has come can be marked as prayed by clicking its tile.
        let idx = crate::log::index(*p).filter(|_| a.today.time(*p) <= now_min);
        let hot = match idx { Some(_) => b.hit(r, Act::Mark(*p)), None => false };
        let tile_hot = crate::anim::to(crate::anim::key(("tile", i)), if hot { 1.0 } else { 0.0 }, 140.0);
        // After Isha the next prayer is tomorrow's Fajr: highlight it with its own time.
        let is_next = a.snap.next == *p;
        let t = if is_next { a.snap.next_minute } else { a.today.time(*p) };
        let dim = *p == Prayer::Chorouq || (!is_next && t <= now_min);
        c.round_fill(r, CARD_R, mix(b.p.panel, b.p.accent, 0.06 * tile_hot));
        c.round_stroke(r, CARD_R, if is_next { b.p.now } else { mix(b.p.rule, b.p.accent, 0.6 * tile_hot) }, if is_next { 1.5 } else { 1.0 });
        if is_next { c.round_fill(R::new(r.x + 14.0, r.y + 10.0, 22.0, 4.0), 2.0, b.p.now); }
        if let Some(k) = idx {
            let (bx, by) = (r.right() - 22.0, r.y + 22.0);
            if a.log.is(day, k) {
                let pop = crate::anim::pulse(crate::anim::key(("mark", day, k)), 0.0);
                let rad = 9.5 * (0.55 + 0.45 * pop);
                c.disc(bx, by, rad, b.p.accent);
                check(c, bx, by, rad / 9.5, b.p.on_accent);
            } else {
                c.circle(bx, by, 9.0, mix(b.p.rule, b.p.accent, 0.3 + 0.7 * tile_hot), 1.5);
            }
        }
        let ink = if dim { b.p.muted } else { b.p.ink };
        c.text(i18n::prayer(b.lang, *p), R::new(r.x + 14.0, r.y + 16.0, r.w - 46.0, 28.0), name_ts(16.0, rtl), ink);
        let tts = if is_next { Ts::new(30.0).display().bold() } else { Ts::new(28.0).display().medium() };
        c.text(&fmt_hm(t, a.s.hour24), R::new(r.x + 14.0, r.y + 48.0, r.w - 28.0, 40.0), tts, if is_next { b.p.accent } else { ink });
    }

    // Two cards: next event, then Ramadan or a Qibla glance.
    let cy = ty + th + 18.0;
    let cw = (w - 64.0 - gap) / 2.0;
    // While the shortcut offer is pending, the cards make room for it below them.
    let offer = !a.s.shortcut_offer_done && !crate::package::is_packaged();
    let ch = (h - cy - 52.0 - if offer { 60.0 } else { 0.0 }).clamp(64.0, 96.0);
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

    // One-time offer for the portable exe, which has no installer: add it to Start and the desktop.
    let oy = cy + ch + 12.0;
    if offer && oy + 48.0 <= h - 40.0 {
        let r = R::new(32.0, oy, w - 64.0, 48.0);
        c.round_fill(r, CARD_R, mix(b.p.panel, b.p.accent, 0.10));
        c.round_stroke(r, CARD_R, mix(b.p.rule, b.p.accent, 0.5), 1.0);
        let mut bx = r.right() - 10.0;
        bx = b.button_auto(bx, r.y + 9.0, i18n::t(b.lang, K::NotNow), Act::ShortcutOffer(false), false);
        bx = b.button_auto(bx, r.y + 9.0, i18n::t(b.lang, K::AddShortcuts), Act::ShortcutOffer(true), true);
        b.txt(i18n::t(b.lang, K::ShortcutOffer), R::new(r.x + 18.0, r.y, (bx - r.x - 24.0).max(40.0), r.h), Ts::new(14.0).medium(), b.p.ink);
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
    let logging = !a.log.days.is_empty();
    for (i, d) in days.iter().enumerate() {
        let ry = body.y + i as f32 * row_h - a.ui.scroll[0];
        if ry + row_h < body.y || ry > body.bottom() { continue; }
        let is_today = d.date == a.now.date;
        if is_today { c.round_fill(R::new(table_x, ry + 1.0, table_w, row_h - 2.0), 6.0, b.p.panel); c.round_fill(R::new(table_x + 3.0, ry + 7.0, 3.0, row_h - 14.0), 1.5, b.p.now); }
        c.hline(table_x, table_x + table_w, ry + row_h - 0.5, b.p.rule);
        let label = format!("{} {}", i18n::weekday(b.lang, d.date.weekday()), d.date.d);
        let weekend = d.date.weekday() == 4; // Friday
        b.txt(&label, R::new(table_x + 12.0, ry, date_w, row_h), Ts::new(13.0).medium(), if weekend { b.p.accent } else { b.p.ink });
        let dd = d.date.days();
        if logging && dd <= a.now.date.days() {
            for k in 0..5 {
                let dx = table_x + date_w - 38.0 + k as f32 * 7.0;
                if a.log.is(dd, k) { c.disc(dx, ry + row_h / 2.0, 2.5, b.p.accent); } else { c.disc_a(dx, ry + row_h / 2.0, 2.0, b.p.muted, 0.35); }
            }
        }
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
    // All four schools, for every place: the user decides. Maliki, Shafi'i and Hanbali share
    // one Asr time; Hanafi is later. In Morocco, Hanafi moves the Ministry's Asr accordingly.
    let end = y + b.card(rx, y, rw, &[52.0]);
    let chosen = a.s.madhab();
    let schools: Vec<(String, Act, bool)> = Madhab::ALL.iter().map(|&m| {
        let k = match m { Madhab::Maliki => K::AsrMaliki, Madhab::Shafii => K::AsrShafii, Madhab::Hanbali => K::AsrHanbali, Madhab::Hanafi => K::AsrHanafi };
        (i18n::t(b.lang, k).to_string(), Act::Madhab(m), m == chosen)
    }).collect();
    b.seg(R::new(rx, y, rw, 52.0), i18n::t(b.lang, K::AsrSchool), &schools);
    y = end + 8.0;
    let note = i18n::t(b.lang, K::AsrNote);
    let note_ts = Ts::new(12.0).wrap();
    let note_h = crate::gfx::measure_h(note, b.style_for(note, note_ts), rw - 2.0 * PAD).max(18.0) + 4.0;
    b.txt(note, R::new(rx + PAD, y, rw - 2.0 * PAD, note_h), note_ts, b.p.muted);
    y += note_h + 22.0;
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
    // The sheet rises 18 dips into place while fading in over the page below.
    let enter = crate::anim::pulse(crate::anim::key("picker"), 0.0);
    let layer = if enter < 1.0 { c.offset_y(18.0 * (1.0 - enter)); c.push_fade(enter) } else { None };
    picker_sheet(b, a, w, h, kind);
    if layer.is_some() { c.pop_fade(); }
    c.offset_y(0.0);
}

fn picker_sheet(b: &mut B, a: &mut App, w: f32, h: f32, kind: Picker) {
    let c = b.c;
    let area = R::new(0.0, MAST_H, w, h - MAST_H);
    c.fill(area, b.p.bg);
    let title = match kind { Picker::Arabic => K::ArabicFont, Picker::Latin => K::LatinFont, Picker::Picture => K::Picture, Picker::Sound => K::Sound, Picker::FajrSound => K::FajrSound };
    b.clip = area;
    b.txt(i18n::t(b.lang, title), R::new(32.0, MAST_H + 14.0, w - 200.0, 36.0), Ts::new(22.0).bold().serif(), b.p.ink);
    let bx = b.button_auto(w - 32.0, MAST_H + 16.0, i18n::t(b.lang, K::Close), Act::ClosePicker, true);
    let rows = sound_rows(kind);
    if matches!(kind, Picker::Sound | Picker::FajrSound) {
        let test = if crate::sound::playing() { K::Stop } else { K::Test };
        let _ = b.button_auto(bx, MAST_H + 16.0, i18n::t(b.lang, test), Act::TestSound, false);
    }
    let list = R::new(32.0, MAST_H + 64.0, w - 64.0, h - MAST_H - 76.0);
    c.hline(list.x, list.right(), list.y - 0.5, b.p.ink);
    let row_h = match kind { Picker::Picture => 88.0, Picker::Sound | Picker::FajrSound => 64.0, _ => 52.0 };
    let n = match kind { Picker::Picture => crate::pictures::PICS.len() + 2, Picker::Sound | Picker::FajrSound => rows.len(), _ => a.ui.font_list.len() + 1 };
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
            Picker::Sound => (Act::SoundMode(SOUNDS[i]), a.s.sound == SOUNDS[i]),
            Picker::FajrSound => (Act::FajrSound(rows[i]), a.s.fajr_sound == rows[i]),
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
            Picker::Sound | Picker::FajrSound => {
                let Some(snd) = rows[i] else {
                    // "Same as the other prayers", naming what that is now.
                    b.txt(i18n::t(b.lang, K::SameAsOthers), R::new(r.x + 22.0, r.y + 8.0, r.w - 44.0, 28.0), Ts::new(15.0).medium(), b.p.ink);
                    b.txt(i18n::t(b.lang, sound_key(a.s.sound)), R::new(r.x + 22.0, r.y + 34.0, r.w - 44.0, 22.0), Ts::new(11.5), b.p.muted);
                    continue;
                };
                b.txt(i18n::t(b.lang, sound_key(snd)), R::new(r.x + 22.0, r.y + 8.0, r.w - 44.0, 28.0), Ts::new(15.0).medium(), b.p.ink);
                let sub = match crate::sound::track(snd) {
                    Some(t) => {
                        let state = if crate::sound::path(t).exists() { i18n::t(b.lang, K::OnThisPc).to_string() } else { format!("{} · {:.1} MB", i18n::t(b.lang, K::DownloadOnce), t.mb) };
                        format!("{} · {}", state, t.credit)
                    }
                    None if snd == Sound::Custom => a.s.custom_sound.as_deref().map(|p| p.rsplit('\\').next().unwrap_or(p).to_string()).unwrap_or_else(|| i18n::t(b.lang, K::FileNone).to_string()),
                    None if snd == Sound::Silent => String::new(),
                    None => i18n::t(b.lang, K::BuiltIn).to_string(),
                };
                b.txt(&sub, R::new(r.x + 22.0, r.y + 34.0, r.w - 44.0, 22.0), Ts::new(11.5), b.p.muted);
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

// ---- Sounds -----------------------------------------------------------------------------

/// The sound picker, in the order it lists them.
const SOUNDS: [Sound; 14] = [
    Sound::AdhanCasablanca, Sound::AdhanMecca, Sound::AdhanMedina, Sound::AdhanFakhri, Sound::AdhanShalkar, Sound::AdhanHistoric,
    Sound::AdhanAzeez, Sound::AdhanAndrewler, Sound::AdhanCalm, Sound::Quran, Sound::Melodic, Sound::Chime, Sound::Custom, Sound::Silent,
];

fn sound_key(s: Sound) -> K {
    match s {
        Sound::Melodic => K::SoundMelodic, Sound::Chime => K::SoundChime, Sound::Custom => K::SoundCustom, Sound::Silent => K::SoundSilent,
        Sound::AdhanCasablanca => K::AdhanCasablanca, Sound::AdhanFakhri => K::AdhanFakhri, Sound::AdhanCalm => K::AdhanCalm, Sound::Quran => K::QuranFatiha,
        Sound::AdhanMecca => K::AdhanMecca, Sound::AdhanMedina => K::AdhanMedina, Sound::AdhanShalkar => K::AdhanShalkar,
        Sound::AdhanHistoric => K::AdhanHistoric, Sound::AdhanAzeez => K::AdhanAzeez, Sound::AdhanAndrewler => K::AdhanAndrewler,
        Sound::AdhanFajrMalmo => K::AdhanFajrMalmo,
    }
}

/// The rows of a sound picker. The Fajr picker starts with "same as the other prayers"
/// and the Fajr-only adhan, which the main picker leaves out.
fn sound_rows(kind: Picker) -> Vec<Option<Sound>> {
    match kind {
        Picker::FajrSound => [None, Some(Sound::AdhanFajrMalmo)].into_iter().chain(SOUNDS.iter().map(|s| Some(*s))).collect(),
        _ => SOUNDS.iter().map(|s| Some(*s)).collect(),
    }
}

// ---- Hadith -----------------------------------------------------------------------------

/// The largest of the sizes whose wrapped text fits the column, else the smallest.
fn fit(text: &str, sizes: &[f32], style: impl Fn(f32) -> Ts, col: R) -> Ts {
    for &s in sizes {
        let ts = style(s);
        if crate::gfx::measure_h(text, ts, col.w) <= col.h { return ts.wrap(); }
    }
    style(*sizes.last().unwrap_or(&12.0)).wrap()
}

fn hadith(b: &mut B, a: &App, w: f32, h: f32) {
    let c = b.c;
    let lang = b.lang;
    let n = crate::hadith::count();
    if n == 0 { return; }
    let today = crate::hadith::of_day(a.now.date.days());
    let i = a.ui.hadith.unwrap_or(today).min(n - 1);
    let top = MAST_H + 20.0;

    // Header: which hadith, and the way through the collection.
    let kicker = if i == today { K::HadithOfDay } else { K::Hadith };
    b.txt(&i18n::t(lang, kicker).to_uppercase(), R::new(32.0, top, 400.0, 20.0), Ts::new(11.0).bold(), b.p.muted);
    let title_ts = if b.rtl { Ts::new(19.0).bold() } else { Ts::new(22.0).bold().serif() };
    b.txt(i18n::t(lang, K::Nawawi), R::new(32.0, top + 18.0, w - 360.0, 36.0), title_ts, b.p.ink);
    let (next, prev) = if b.rtl { ("‹", "›") } else { ("›", "‹") };
    let mut bx = b.button_auto(w - 32.0, top + 12.0, next, Act::HadithStep(1), false);
    let num = format!("{} / {}", i + 1, n);
    let nw = measure(&num, Ts::new(14.0).display().medium()) + 16.0;
    c.text(&num, R::new(bx - nw + 8.0, top + 9.0, nw, 36.0), Ts::new(14.0).display().medium().center(), b.p.ink);
    bx -= nw + 4.0;
    bx = b.button_auto(bx, top + 12.0, prev, Act::HadithStep(-1), false);
    if i != today { let _ = b.button_auto(bx - 4.0, top + 12.0, i18n::t(lang, K::Today), Act::HadithStep(0), true); }

    // The card: Arabic on its own in the Arabic interface; elsewhere Arabic on the
    // right, the translation on the left.
    let card = R::new(32.0, top + 64.0, w - 64.0, h - top - 64.0 - 52.0);
    c.round_fill(card, CARD_R, b.p.panel);
    c.round_stroke(card, CARD_R, b.p.rule, 1.0);
    let enter = crate::anim::pulse(crate::anim::key("hadith"), 0.0);
    let layer = if enter < 1.0 { c.push_fade(enter) } else { None };
    let ar = crate::hadith::arabic(i);
    // Under the mirrored Arabic layout, "left" lands on the right edge.
    let rt = b.rtl;
    let arabic_style = move |s: f32| { let t = Ts::new(s).arabic().rtl(true); if rt { t } else { t.right() } };
    let ar_sizes = [30.0, 28.0, 26.0, 24.0, 22.0, 20.0, 18.0, 17.0, 16.0, 15.0, 14.0];
    match crate::hadith::translation(i, lang) {
        None => {
            let col = card.inset(28.0);
            c.text(ar, col, fit(ar, &ar_sizes, arabic_style, col), b.p.ink);
        }
        Some((tr, fallback)) => {
            let inner = card.inset(28.0);
            let colw = (inner.w - 40.0) / 2.0;
            let right = R::new(inner.right() - colw, inner.y, colw, inner.h);
            let mut left = R::new(inner.x, inner.y, colw, inner.h);
            c.line(inner.x + colw + 20.0, inner.y + 4.0, inner.x + colw + 20.0, inner.bottom() - 4.0, b.p.rule, 1.0);
            c.text(ar, right, fit(ar, &ar_sizes, arabic_style, right), b.p.ink);
            if fallback {
                b.txt(&i18n::t(lang, K::InEnglish).to_uppercase(), R::new(left.x, left.y - 4.0, left.w, 18.0), Ts::new(10.5).bold(), b.p.muted);
                left = R::new(left.x, left.y + 20.0, left.w, left.h - 20.0);
            }
            let sizes = [19.0, 18.0, 17.0, 16.0, 15.0, 14.0, 13.5, 13.0, 12.5, 12.0, 11.5];
            c.text(tr, left, fit(tr, &sizes, |s| Ts::new(s), left), b.p.ink);
        }
    }
    if layer.is_some() { c.pop_fade(); }
    b.txt(&format!("← →  ·  Hadith API (fawazahmed0) · public domain"), R::new(32.0, h - 44.0, w - 64.0, 24.0), Ts::new(11.0), b.p.muted);
}

// ---- Practice ---------------------------------------------------------------------------

/// The after-prayer tasbih: 33 of each, the last one 34, making 100.
const PHRASES: [(&str, &str); 3] = [("سبحان الله", "SubhanAllah"), ("الحمد لله", "Alhamdulillah"), ("الله أكبر", "Allahu Akbar")];

/// A check mark centred on (x, y), scaled by s. It is a symbol, not text: it keeps its
/// shape in right-to-left layouts.
fn check(c: &Canvas, x: f32, y: f32, s: f32, col: Rgb) {
    let m = c.mirror();
    let x = if m > 0.0 { m - x } else { x };
    c.set_mirror(0.0);
    c.polyline(&[(x - 4.6 * s, y + 0.4 * s), (x - 1.6 * s, y + 3.6 * s), (x + 4.6 * s, y - 3.8 * s)], col, 1.0, (2.2 * s).max(1.3));
    c.set_mirror(m);
}

fn practice(b: &mut B, a: &App, w: f32, h: f32) {
    let c = b.c;
    let lang = b.lang;
    let top = MAST_H + 20.0;
    let gap = 20.0;
    let lw = ((w - 64.0 - gap) * 0.5).floor();
    let ch = h - top - 24.0;

    // Left card: the tasbih counter.
    let lc = R::new(32.0, top, lw, ch);
    c.round_fill(lc, CARD_R, b.p.panel);
    c.round_stroke(lc, CARD_R, b.p.rule, 1.0);
    b.txt(&i18n::t(lang, K::Tasbih).to_uppercase(), R::new(lc.x + 20.0, lc.y + 18.0, 160.0, 20.0), Ts::new(11.0).bold(), b.p.muted);
    let seq = a.ui.tasbih_seq;
    b.seg(R::new(lc.x, lc.y + 6.0, lc.w - 4.0, 44.0), "", &[
        ("33 · 33 · 34".to_string(), Act::TasbihSeq(true), seq),
        (i18n::t(lang, K::FreeCount).to_string(), Act::TasbihSeq(false), !seq),
    ]);
    let n = a.ui.tasbih;
    // A phase shows its full ring on its last count, then the next one starts at 1.
    let (phase, in_phase, target, done) = if seq {
        let phase = if n == 0 { 0 } else { (((n - 1) / 33) as usize).min(2) };
        (phase, n - [0, 33, 66][phase], if phase == 2 { 34 } else { 33 }, n >= 100)
    } else {
        (0, if n == 0 { 0 } else { (n - 1) % 33 + 1 }, 33, false)
    };
    let body_top = lc.y + 60.0;
    let body_h = lc.h - 60.0 - 130.0;
    let radius = ((lc.w * 0.5) - 48.0).min(body_h * 0.5 - 6.0).clamp(64.0, 150.0);
    let (cx, cy) = (lc.x + lc.w / 2.0, body_top + body_h / 2.0);
    let ring = R::new(cx - radius - 12.0, cy - radius - 12.0, 2.0 * radius + 24.0, 2.0 * radius + 24.0);
    let hot = b.hit(ring, Act::Count);
    let th = crate::anim::to(crate::anim::key("ring-hot"), if hot { 1.0 } else { 0.0 }, 160.0);
    c.circle(cx, cy, radius, mix(b.p.rule, b.p.accent, 0.25 * th), 12.0);
    let frac = crate::anim::to(crate::anim::key(("ring", phase)), in_phase as f32 / target as f32, 240.0);
    let ink = if done { b.p.now } else { b.p.accent };
    if frac > 0.002 {
        let steps = ((120.0 * frac).ceil() as usize).max(2);
        let pts: Vec<(f32, f32)> = (0..=steps).map(|i| {
            let ang = -std::f32::consts::FRAC_PI_2 + std::f32::consts::TAU * frac * i as f32 / steps as f32;
            (cx + radius * ang.cos(), cy + radius * ang.sin())
        }).collect();
        c.polyline(&pts, ink, 1.0, 12.0);
        c.disc(pts[0].0, pts[0].1, 6.0, ink);
        c.disc(pts[steps].0, pts[steps].1, 6.0, ink);
    }
    // The number gives a small press on every count.
    let press = crate::anim::pulse(crate::anim::key("count"), 0.0);
    let big = if seq { in_phase.to_string() } else { n.to_string() };
    c.text(&big, R::new(cx - radius, cy - 50.0, 2.0 * radius, 80.0), Ts::new(64.0 + 8.0 * (1.0 - press)).display().bold().center(), if done { b.p.now } else { b.p.ink });
    let sub = if seq { format!("/ {target}") } else { format!("{in_phase} / 33") };
    c.text(&sub, R::new(cx - radius, cy + 28.0, 2.0 * radius, 22.0), Ts::new(15.0).display().center(), b.p.muted);
    if seq {
        for k in 0..3 {
            let dx = cx + (k as f32 - 1.0) * 14.0;
            let filled = done || k < phase;
            if filled { c.disc(dx, cy + 62.0, 3.5, b.p.accent); } else if k == phase { c.disc_a(dx, cy + 62.0, 3.5, b.p.accent, 0.45); } else { c.circle(dx, cy + 62.0, 3.0, b.p.rule, 1.0); }
        }
    }
    let py = cy + radius + 22.0;
    let (ar, la) = if seq { PHRASES[phase] } else { ("سبحان الله وبحمده", "SubhanAllahi wa bihamdihi") };
    if done {
        b.txt(i18n::t(lang, K::Done), R::new(lc.x, py, lc.w, 44.0), Ts::new(22.0).medium().center(), b.p.now);
    } else {
        c.text(ar, R::new(lc.x + 16.0, py - 4.0, lc.w - 32.0, 44.0), Ts::new(26.0).callig().center().rtl(true), b.p.ink);
        if !b.rtl { c.text(la, R::new(lc.x, py + 40.0, lc.w, 20.0), Ts::new(13.0).center(), b.p.muted); }
    }
    let by = lc.bottom() - 52.0;
    b.txt(i18n::t(lang, K::TasbihHint), R::new(lc.x + 20.0, by, lc.w - 170.0, 36.0), Ts::new(12.0), b.p.muted);
    let _ = b.button_auto(lc.right() - 16.0, by + 3.0, i18n::t(lang, K::Reset), Act::CountReset, false);

    // Right card: the prayer log.
    let rc = R::new(lc.right() + gap, top, w - 64.0 - lw - gap, ch);
    c.round_fill(rc, CARD_R, b.p.panel);
    c.round_stroke(rc, CARD_R, b.p.rule, 1.0);
    b.txt(&i18n::t(lang, K::PrayerLog).to_uppercase(), R::new(rc.x + 20.0, rc.y + 18.0, rc.w - 40.0, 20.0), Ts::new(11.0).bold(), b.p.muted);
    let day = a.now.date.days();
    let now_min = (a.now.secs / 60) as u16;
    let streak = a.log.streak(day);
    let today_n = a.log.count(day);
    let fy = rc.y + 46.0;
    let half = (rc.w - 40.0) / 2.0;
    c.text(&streak.to_string(), R::new(rc.x + 20.0, fy, half, 56.0), Ts::new(46.0).display().bold(), b.p.ink);
    b.txt(i18n::t(lang, K::StreakDays), R::new(rc.x + 20.0, fy + 56.0, half, 20.0), Ts::new(12.5), b.p.muted);
    c.text(&format!("{today_n}/5"), R::new(rc.x + 20.0 + half, fy, half, 56.0), Ts::new(46.0).display().bold(), if today_n == 5 { b.p.now } else { b.p.ink });
    b.txt(i18n::t(lang, K::PrayedToday), R::new(rc.x + 20.0 + half, fy + 56.0, half, 20.0), Ts::new(12.5), b.p.muted);

    let gy = fy + 94.0;
    let name_w = 92.0;
    let col_w = (rc.w - 40.0 - name_w) / 5.0;
    for (k, p) in Prayer::OBLIGATORY.iter().enumerate() {
        b.txt(i18n::prayer(lang, *p), R::new(rc.x + 20.0 + name_w + k as f32 * col_w, gy, col_w, 22.0), Ts::new(11.5).bold().center(), b.p.muted);
    }
    let rows_top = gy + 28.0;
    let row_h = ((rc.bottom() - 56.0 - rows_top) / 7.0).clamp(26.0, 44.0);
    for j in 0..7i64 {
        let d = day - 6 + j;
        let date = Date::from_days(d);
        let ry = rows_top + j as f32 * row_h;
        if d == day { c.round_fill(R::new(rc.x + 8.0, ry + 1.0, rc.w - 16.0, row_h - 2.0), RAD, mix(b.p.panel, b.p.accent, 0.07)); }
        let label = format!("{} {}", i18n::weekday(lang, date.weekday()), date.d);
        b.txt(&label, R::new(rc.x + 20.0, ry, name_w, row_h), Ts::new(13.0).medium(), if d == day { b.p.ink } else { b.p.muted });
        for k in 0..5usize {
            let (dx, dy) = (rc.x + 20.0 + name_w + (k as f32 + 0.5) * col_w, ry + row_h / 2.0);
            if d == day && a.today.time(Prayer::OBLIGATORY[k]) > now_min {
                c.circle(dx, dy, 8.0, mix(b.p.panel, b.p.rule, 0.6), 1.0);
                continue;
            }
            let hot = b.hit(R::new(dx - 15.0, dy - 15.0, 30.0, 30.0), Act::MarkDay(d, k as u8));
            let t = crate::anim::to(crate::anim::key(("dot", d, k)), if hot { 1.0 } else { 0.0 }, 140.0);
            if a.log.is(d, k) {
                let pop = crate::anim::pulse(crate::anim::key(("mark", d, k)), 0.0);
                let rad = 8.5 * (0.55 + 0.45 * pop) + 1.0 * t;
                c.disc(dx, dy, rad, b.p.accent);
                check(c, dx, dy, rad / 9.5, b.p.on_accent);
            } else {
                c.circle(dx, dy, 8.0, mix(b.p.rule, b.p.accent, 0.25 + 0.75 * t), 1.5);
            }
        }
    }
    b.txt(i18n::t(lang, K::MarkHint), R::new(rc.x + 20.0, rc.bottom() - 50.0, rc.w - 40.0, 38.0), Ts::new(12.0), b.p.muted);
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
    let chips_h = 88.0;
    let end = y + b.card(x, y, colw, &[rh, rh, chips_h, rh]);
    b.toggle(R::new(x, y, colw, rh), i18n::t(lg, K::Pill), s.pill_enabled, Act::Pill); y += rh;
    {
        use crate::model::PillPlace as P;
        b.seg(R::new(x, y, colw, rh), i18n::t(lg, K::Position), &[
            (i18n::t(lg, K::PlaceAuto).into(), Act::PillPlace(P::Auto), s.pill_place == P::Auto),
            (i18n::t(lg, K::PlaceClock).into(), Act::PillPlace(P::Clock), s.pill_place == P::Clock),
            (i18n::t(lg, K::PlaceStart).into(), Act::PillPlace(P::Start), s.pill_place == P::Start),
        ]);
        y += rh;
    }
    {
        use crate::model::pill_part as P;
        let on = |bit: u8| s.pill_show & bit != 0;
        b.chips("pill", R::new(x, y, colw, chips_h), i18n::t(lg, K::Shows), &[
            (i18n::t(lg, K::PartLogo).into(), Act::PillPart(P::LOGO), on(P::LOGO)),
            (i18n::t(lg, K::PartPrayer).into(), Act::PillPart(P::NAME), on(P::NAME)),
            (i18n::t(lg, K::PartTime).into(), Act::PillPart(P::TIME), on(P::TIME)),
            (i18n::t(lg, K::PartCountdown).into(), Act::PillPart(P::COUNTDOWN), on(P::COUNTDOWN)),
            (i18n::t(lg, K::Hijri).into(), Act::PillPart(P::HIJRI), on(P::HIJRI)),
            (i18n::t(lg, K::PartBar).into(), Act::PillPart(P::BAR), on(P::BAR)),
        ]);
        y += chips_h;
    }
    b.stepper(R::new(x, y, colw, rh), i18n::t(lg, K::PillShift), &format!("{} px", s.pill_offset), Act::PillShift(-8), Act::PillShift(8));
    y = end + gap;

    b.section(x, y, colw, i18n::t(lg, K::Widget)); y += 24.0;
    let end = y + b.card(x, y, colw, &[rh, chips_h, rh, rh, rh]);
    b.toggle(R::new(x, y, colw, rh), i18n::t(lg, K::Widget), s.widget_enabled, Act::Widget); y += rh;
    {
        use crate::model::widget_part as P;
        let on = |bit: u8| s.widget_show & bit != 0;
        b.chips("widget", R::new(x, y, colw, chips_h), i18n::t(lg, K::Shows), &[
            (i18n::t(lg, K::PartDate).into(), Act::WidgetPart(P::DATE), on(P::DATE)),
            (i18n::t(lg, K::Hijri).into(), Act::WidgetPart(P::HIJRI), on(P::HIJRI)),
            (i18n::t(lg, K::PartNext).into(), Act::WidgetPart(P::NEXT), on(P::NEXT)),
            (i18n::t(lg, K::PartTimes).into(), Act::WidgetPart(P::TIMES), on(P::TIMES)),
            (i18n::t(lg, K::Sunrise).into(), Act::WidgetPart(P::SUNRISE), on(P::SUNRISE)),
            (i18n::t(lg, K::PartCountdown).into(), Act::WidgetPart(P::COUNTDOWN), on(P::COUNTDOWN)),
        ]);
        y += chips_h;
    }
    {
        use crate::model::WidgetSize as Z;
        b.seg(R::new(x, y, colw, rh), i18n::t(lg, K::Size), &[
            (i18n::t(lg, K::Small).into(), Act::WidgetSize(Z::Small), s.widget_size == Z::Small),
            (i18n::t(lg, K::Medium).into(), Act::WidgetSize(Z::Medium), s.widget_size == Z::Medium),
            (i18n::t(lg, K::Large).into(), Act::WidgetSize(Z::Large), s.widget_size == Z::Large),
        ]);
        y += rh;
    }
    b.toggle(R::new(x, y, colw, rh), i18n::t(lg, K::WidgetLock), s.widget_locked, Act::WidgetLock); y += rh;
    b.stepper(R::new(x, y, colw, rh), i18n::t(lg, K::WidgetOpacity), &format!("{}%", s.widget_opacity), Act::Opacity(-5), Act::Opacity(5));
    y = end + gap;

    b.section(x, y, colw, i18n::t(lg, K::Notifications)); y += 24.0;
    let alerts_h = 88.0;
    let end = y + b.card(x, y, colw, &[rh, rh, rh, rh, alerts_h]);
    b.choice(R::new(x, y, colw, rh), i18n::t(lg, K::Sound), i18n::t(lg, sound_key(s.sound)), Act::OpenPicker(Picker::Sound)); y += rh;
    let mut bx = x + colw - PAD;
    let test = if crate::sound::playing() { K::Stop } else { K::Test };
    bx = b.button_auto(bx, y + 11.0, i18n::t(lg, test), Act::TestSound, false);
    if s.sound == Sound::Custom {
        bx = b.button_auto(bx, y + 11.0, i18n::t(lg, K::Choose), Act::ChooseSound, false);
        let file = s.custom_sound.as_deref().map(|p| p.rsplit('\\').next().unwrap_or(p)).unwrap_or(i18n::t(lg, K::FileNone));
        b.txt(file, R::new(x + PAD, y, (bx - x - PAD * 2.0).max(40.0), rh), Ts::new(12.0), b.p.muted);
    } else if crate::shell::sound_busy() {
        b.txt(i18n::t(lg, K::Downloading), R::new(x + PAD, y, (bx - x - PAD * 2.0).max(40.0), rh), Ts::new(12.0), b.p.muted);
    }
    y += rh;
    let fajr = match s.fajr_sound { Some(f) => i18n::t(lg, sound_key(f)), None => i18n::t(lg, K::SameAsOthers) };
    b.choice(R::new(x, y, colw, rh), i18n::t(lg, K::FajrSound), fajr, Act::OpenPicker(Picker::FajrSound)); y += rh;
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
    // The MSIX package gets its Start menu entry from Windows; only the portable exe needs these.
    let portable = !crate::package::is_packaged();
    let rows = [rh; 3];
    let end = y + b.card(x, y, colw, &rows[..if portable { 3 } else { 1 }]);
    b.toggle(R::new(x, y, colw, rh), i18n::t(lg, K::Autostart), s.autostart, Act::Autostart);
    if portable {
        use crate::shortcut::Place;
        let sc = a.ui.shortcuts;
        b.toggle(R::new(x, y + rh, colw, rh), i18n::t(lg, K::StartMenuShortcut), sc[0], Act::Shortcut(Place::StartMenu));
        b.toggle(R::new(x, y + 2.0 * rh, colw, rh), i18n::t(lg, K::DesktopShortcut), sc[1], Act::Shortcut(Place::Desktop));
    }
    y = end + 28.0;

    a.ui.content_h[0] = y - top;
    c.unclip();
    a.ui.scroll[0] = a.ui.scroll[0].clamp(0.0, (a.ui.content_h[0] - (h - MAST_H) + 32.0).max(0.0));
}

#[allow(dead_code)]
fn _unused(_: Date) {}
