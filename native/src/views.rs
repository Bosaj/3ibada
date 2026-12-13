//! Drawing for the small surfaces: taskbar pill, flyout, desktop widget, adhan banner.
//! One visual idea throughout: a railway departures board. Flat paper, ink, hairline rules,
//! tabular numerals, a single saffron marker for "next".
use crate::app::App;
use crate::countdown::fmt_remaining;
use crate::gfx::*;
use crate::i18n::{self, K};
use crate::model::*;
use crate::time::fmt_hm;

pub struct Look { pub p: Pal, pub lang: Lang, pub rtl: bool }

pub fn look(a: &App) -> Look { Look { p: pal(a.dark), lang: a.s.lang, rtl: a.s.lang.is_rtl() } }

/// Prayer names are drawn in the body face when Arabic (the display face has no Arabic glyphs).
pub fn name_ts(size: f32, rtl: bool) -> Ts {
    // Sitka serif for Latin names; Aldhabi (Maghribi) for Arabic, whose tall strokes need a smaller size.
    if rtl { Ts::new(size * 1.2).arabic().rtl(true) } else { Ts::new(size).bold().serif() }
}

// ---- identity: the sky of the day ------------------------------------------------------

/// Text colour on the sky band.
pub const BAND_INK: Rgb = 0xF6F1E7;
pub const SAFFRON: Rgb = 0xF2B632;
/// Night, dawn, morning, noon, afternoon, sunset: indigo, plum, zellige green,
/// Majorelle blue, ochre, terracotta.
pub const SKY: [Rgb; 6] = [0x1B2048, 0x4A3B6B, 0x0E6655, 0x2B35B0, 0x9A5412, 0xA63A26];

/// Which part of the day it is, from today's times.
pub fn period(a: &App) -> usize {
    let m = (a.now.secs / 60) as u16;
    let t = &a.today.t;
    (0..6).rev().find(|&i| m >= t[i]).map(|i| if i == 5 { 0 } else { i + 1 }).unwrap_or(0)
}

pub fn sky(a: &App) -> Rgb { SKY[period(a)] }

/// Palette for text drawn on the band.
pub fn band_look(a: &App) -> Look {
    let mut p = pal(a.dark);
    let s = sky(a);
    p.ink = BAND_INK; p.muted = 0xD9D1C3; p.accent = SAFFRON; p.rule = s; p.panel = s; p.now = SAFFRON;
    Look { p, lang: a.s.lang, rtl: a.s.lang.is_rtl() }
}

/// The sky band with its zellige field.
pub fn band(c: &Canvas, a: &App, r: R, field: R) {
    c.fill(r, sky(a));
    c.zellige(field, 46.0, BAND_INK, 0.11, 1.0);
}

/// The band with a photograph under a veil of the sky colour, and its credit.
pub fn band_photo(c: &Canvas, a: &App, r: R, p: &crate::pictures::Pic) {
    c.fill(r, sky(a));
    if c.photo(&crate::pictures::path(p), r, 1.0) { c.fill_a(r, sky(a), 0.6); }
    c.zellige(R::new(r.x + r.w * 0.52, r.y, r.w * 0.48, r.h), 46.0, BAND_INK, 0.05, 1.0);
    // Two runs, each in its own direction: what and where at the start, the credit at the end.
    let rtl = a.s.lang.is_rtl();
    let what = format!("{} · {}", crate::pictures::name(p, a.s.lang), p.place);
    let line = R::new(r.x + 24.0, r.bottom() - 22.0, r.w - 48.0, 18.0);
    let credit = crate::pictures::credit(p);
    let cw = measure(&credit, Ts::new(10.0));
    c.text_a(&credit, line, Ts::new(10.0).right(), BAND_INK, 0.7);
    c.text_a(&what, R::new(line.x, line.y, (line.w - cw - 14.0).max(0.0), line.h), Ts::new(11.0).medium().right().rtl(rtl), BAND_INK, 0.85);
}

/// The sun's path across the day: arc between sunrise and Maghrib, a shallow dip at
/// night, a tick for each prayer and a saffron dot for now.
pub fn day_arc(c: &Canvas, a: &App, r: R) {
    use std::f32::consts::PI;
    let t = &a.today.t;
    let (rise, set) = (t[1] as f32, (t[4] as f32).max(t[1] as f32 + 60.0));
    let base = r.y + r.h * 0.68;
    let (hgt, dip) = (r.h * 0.58, r.h * 0.14);
    let x_of = |m: f32| r.x + r.w * (m / 1440.0);
    let y_of = |m: f32| {
        if m >= rise && m <= set { base - hgt * (PI * (m - rise) / (set - rise)).sin() }
        else {
            let night = 1440.0 - (set - rise);
            let k = if m > set { m - set } else { m + 1440.0 - set };
            base + dip * (PI * k / night).sin()
        }
    };
    c.polyline(&[(r.x, base), (r.right(), base)], BAND_INK, 0.28, 1.0);
    let pts: Vec<(f32, f32)> = (0..=144).map(|i| { let m = i as f32 * 10.0; (x_of(m), y_of(m)) }).collect();
    c.polyline(&pts, BAND_INK, 0.85, 1.5);
    let rtl = a.s.lang.is_rtl();
    for (i, p) in Prayer::ALL.iter().enumerate() {
        let m = t[i] as f32;
        let (x, y) = (x_of(m), y_of(m));
        c.disc(x, y, 3.5, BAND_INK);
        // Day prayers are labelled above the arc; the close pairs at dawn and dusk are staggered below.
        let ly = match i { 2 | 3 => y - 30.0, 0 | 4 => base + 10.0, _ => base + 28.0 };
        c.text_a(i18n::prayer(a.s.lang, *p), R::new(x - 50.0, ly, 100.0, 18.0), Ts::new(11.5).medium().center().rtl(rtl), BAND_INK, 0.8);
    }
    let nm = a.now.secs as f32 / 60.0;
    let (nx, ny) = (x_of(nm), y_of(nm));
    c.disc_a(nx, ny, 11.0, SAFFRON, 0.25);
    c.disc(nx, ny, 5.5, SAFFRON);
}

fn upper_if_latin(s: &str, rtl: bool) -> String { if rtl { s.to_string() } else { s.to_uppercase() } }

// ---- taskbar pill -----------------------------------------------------------------------

struct Seg { text: String, ts: Ts, color: Rgb, w: f32 }

fn pill_segments(a: &App, l: &Look) -> Vec<Seg> {
    let l = &Look { p: pal(a.taskbar_dark), lang: l.lang, rtl: l.rtl };
    let name = upper_if_latin(i18n::prayer(l.lang, a.snap.next), l.rtl);
    let time = fmt_hm(a.snap.next_minute, a.s.hour24);
    let rem = fmt_remaining(a.snap.remaining, false);
    let mk = |text: String, ts: Ts, color: Rgb| { let w = measure(&text, ts) + 1.0; Seg { text, ts, color, w } };
    vec![
        mk(name, name_ts(12.0, l.rtl), l.p.muted),
        mk(time, Ts::new(17.0).bold().display(), l.p.ink),
        mk(rem, Ts::new(12.0).display(), l.p.accent),
    ]
}

pub fn pill_size(a: &App, bar_dip: f32) -> (f32, f32) {
    let l = look(a);
    let segs = pill_segments(a, &l);
    let w = 12.0 + 14.0 + 8.0 + segs.iter().map(|s| s.w).sum::<f32>() + 8.0 * (segs.len() as f32 - 1.0) + 12.0;
    (w.ceil(), (bar_dip - 6.0).clamp(26.0, 36.0))
}

pub fn draw_pill(c: &Canvas, a: &App, w: f32, h: f32, hot: bool) {
    // The pill belongs to the taskbar, so it follows the taskbar theme, not the app theme.
    let l = Look { p: pal(a.taskbar_dark), lang: a.s.lang, rtl: a.s.lang.is_rtl() };
    // See-through: the taskbar shows behind the text. A near-invisible fill keeps the
    // whole pill clickable (fully transparent pixels let clicks fall through), and on
    // hover it lights up like a taskbar button.
    c.fill_a(R::new(0.0, 0.0, w, h), l.p.panel, 0.012);
    if hot { c.round_fill_a(R::new(1.0, 2.0, w - 2.0, h - 5.0), 5.0, l.p.ink, 0.09); }
    let segs = pill_segments(a, &l);
    let cy = h / 2.0 - 1.0;
    let mut x = if l.rtl { w - 12.0 } else { 12.0 };
    let star_x = if l.rtl { x - 7.0 } else { x + 7.0 };
    crate::logo::draw_small(c, star_x, cy, 16.0, l.p.now);
    x = if l.rtl { x - 14.0 - 8.0 } else { x + 14.0 + 8.0 };
    for s in &segs {
        let r = if l.rtl { R::new(x - s.w, 0.0, s.w, h - 2.0) } else { R::new(x, 0.0, s.w, h - 2.0) };
        c.text(&s.text, r, s.ts, s.color);
        x = if l.rtl { x - s.w - 8.0 } else { x + s.w + 8.0 };
    }
    // Progress hairline: how far through the gap between the last and the next prayer.
    let track = R::new(10.0, h - 3.0, w - 20.0, 2.0);
    c.round_fill_a(track, 1.0, l.p.ink, 0.16);
    let pw = (track.w * a.snap.progress as f32).clamp(0.0, track.w);
    c.round_fill(if l.rtl { R::new(track.right() - pw, track.y, pw, 2.0) } else { R::new(track.x, track.y, pw, 2.0) }, 1.0, l.p.accent);
}

// ---- shared ledger ----------------------------------------------------------------------

pub fn ledger(c: &Canvas, a: &App, l: &Look, r: R, row_h: f32, name_sz: f32, time_sz: f32) {
    let now_min = (a.now.secs / 60) as u16;
    for (i, p) in Prayer::ALL.iter().enumerate() {
        let y = r.y + i as f32 * row_h;
        let is_next = a.snap.next == *p;
        let t = if is_next { a.snap.next_minute } else { a.today.time(*p) };
        let passed = !is_next && t <= now_min;
        let marker = *p == Prayer::Chorouq;
        let ink = if is_next { l.p.ink } else if passed || marker { l.p.muted } else { l.p.ink };

        c.hline(r.x, r.right(), y + row_h - 0.5, l.p.rule);
        if is_next {
            let bx = if l.rtl { r.right() - 3.0 } else { r.x };
            c.fill(R::new(bx, y + 6.0, 3.0, row_h - 13.0), l.p.now);
        }
        let name = i18n::prayer(l.lang, *p);
        let name_ts = if marker { Ts::new(name_sz - 2.0).rtl(l.rtl) } else { name_ts(name_sz, l.rtl) };
        let time = fmt_hm(t, a.s.hour24);
        let tts = Ts::new(time_sz).display().medium();
        let inset = 14.0;
        if l.rtl {
            c.text(name, R::new(r.x + r.w * 0.45, y, r.w * 0.55 - inset, row_h), name_ts.right(), ink);
            c.text(&time, R::new(r.x + inset, y, r.w * 0.45, row_h), tts, ink);
        } else {
            c.text(name, R::new(r.x + inset, y, r.w * 0.55, row_h), name_ts, ink);
            c.text(&time, R::new(r.x + r.w * 0.45, y, r.w * 0.55 - inset, row_h), tts.right(), ink);
        }
    }
}

fn header(c: &Canvas, a: &App, l: &Look, w: f32, h: f32) {
    let city = a.s.location.display(l.lang).to_string();
    let wd = i18n::weekday(l.lang, a.today.date.weekday());
    let hijri = a.today.hijri.format(l.lang);
    let date = format!("{} {} {}", wd, a.today.date.d, i18n::month_name(l.lang, a.today.date.m));
    let (left_sz, right_sz) = (Ts::new(14.0).bold().rtl(l.rtl), Ts::new(11.5).rtl(l.rtl));
    let pad = 16.0;
    let half = (w - 2.0 * pad) * 0.55;
    if l.rtl {
        c.text(&city, R::new(w - pad - half, 6.0, half, h * 0.5), left_sz.right(), l.p.ink);
        c.text(&hijri, R::new(w - pad - half, h * 0.5 - 2.0, half, h * 0.45), right_sz.right(), l.p.muted);
        c.text(&date, R::new(pad, 6.0, w - 2.0 * pad - half, h * 0.5), right_sz, l.p.muted);
    } else {
        c.text(&city, R::new(pad, 6.0, half, h * 0.5), left_sz, l.p.ink);
        c.text(&hijri, R::new(pad, h * 0.5 - 2.0, half, h * 0.45), right_sz, l.p.muted);
        c.text(&date, R::new(w - pad - (w - 2.0 * pad - half), 6.0, w - 2.0 * pad - half, h * 0.5), right_sz.right(), l.p.muted);
    }
    c.hline(0.0, w, h - 0.5, l.p.rule);
}

fn hero(c: &Canvas, a: &App, l: &Look, r: R, name_sz: f32, time_sz: f32) {
    let label = upper_if_latin(i18n::t(l.lang, K::Next), l.rtl);
    let name = i18n::prayer(l.lang, a.snap.next);
    let time = fmt_hm(a.snap.next_minute, a.s.hour24);
    let mut phrase = i18n::remaining_phrase(l.lang, a.snap.remaining);
    let ramadan = if a.s.ramadan_mode { crate::events::ramadan_day(&a.today) } else { None };
    if let Some(d) = ramadan {
        phrase = format!("{phrase}  ·  {} {d} · {} {}", i18n::t(l.lang, K::Ramadan), i18n::t(l.lang, K::Iftar), fmt_hm(a.today.time(Prayer::Maghrib), a.s.hour24));
    } else if let Some((e, n)) = crate::events::next_event(&a.today) {
        if n <= 1 {
            let when = if n == 0 { i18n::t(l.lang, K::Today2) } else { i18n::t(l.lang, K::Tomorrow) };
            phrase = format!("{phrase}  ·  {} {when}", crate::events::name(l.lang, e));
        }
    }
    let pad = 16.0;
    let (lx, lw) = (r.x + pad, r.w - 2.0 * pad);
    let label_ts = Ts::new(10.5).bold().rtl(l.rtl);
    if l.rtl {
        c.text(&label, R::new(lx, r.y + 4.0, lw, 16.0), label_ts.right(), l.p.muted);
        c.text(name, R::new(lx + lw * 0.5, r.y + 18.0, lw * 0.5, 34.0), name_ts(name_sz, true).right(), l.p.ink);
        c.text(&time, R::new(lx, r.y + 18.0, lw * 0.5, 34.0), Ts::new(time_sz).bold().display(), l.p.accent);
        c.text(&phrase, R::new(lx, r.y + 52.0, lw, 18.0), Ts::new(12.0).rtl(true).right(), l.p.muted);
    } else {
        c.text(&label, R::new(lx, r.y + 4.0, lw, 16.0), label_ts, l.p.muted);
        c.text(name, R::new(lx, r.y + 18.0, lw * 0.5, 34.0), name_ts(name_sz, false), l.p.ink);
        c.text(&time, R::new(lx + lw * 0.5, r.y + 18.0, lw * 0.5, 34.0), Ts::new(time_sz).bold().display().right(), l.p.accent);
        c.text(&phrase, R::new(lx, r.y + 52.0, lw, 18.0), Ts::new(12.0), l.p.muted);
    }
}

// ---- flyout -----------------------------------------------------------------------------

pub const FLYOUT_W: f32 = 304.0;
pub const FLYOUT_H: f32 = 56.0 + 78.0 + 6.0 * 32.0 + 42.0;
pub const FLYOUT_FOOT: f32 = 42.0;

pub fn draw_flyout(c: &Canvas, a: &App, w: f32, h: f32) {
    let l = look(a);
    c.clear(l.p.panel);
    band(c, a, R::new(0.0, 0.0, w, 134.0), R::new(w * 0.56, 0.0, w * 0.44, 134.0));
    let bl = band_look(a);
    header(c, a, &bl, w, 56.0);
    hero(c, a, &bl, R::new(0.0, 60.0, w, 74.0), 26.0, 26.0);
    ledger(c, a, &l, R::new(0.0, 134.0, w, 192.0), 32.0, 14.0, 15.0);
    let fy = h - FLYOUT_FOOT;
    c.fill(R::new(0.0, fy, w, FLYOUT_FOOT), l.p.bg);
    c.hline(0.0, w, fy + 0.5, l.p.rule);
    let open = i18n::t(l.lang, K::OpenStudio);
    let src = i18n::source(l.lang, a.today.source);
    let ts = Ts::new(12.5).bold().rtl(l.rtl);
    if l.rtl {
        c.text(open, R::new(w - 16.0 - 150.0, fy, 150.0, FLYOUT_FOOT), ts.right(), l.p.accent);
        c.text(src, R::new(10.0, fy, w - 190.0, FLYOUT_FOOT), Ts::new(10.5).rtl(true), l.p.muted);
    } else {
        c.text(open, R::new(16.0, fy, 150.0, FLYOUT_FOOT), ts, l.p.accent);
        c.text(src, R::new(130.0, fy, w - 146.0, FLYOUT_FOOT), Ts::new(10.5).right(), l.p.muted);
    }
    c.stroke(R::new(0.0, 0.0, w, h), l.p.rule, 1.0);
}

// ---- desktop widget ---------------------------------------------------------------------

pub const WIDGET_W: f32 = 252.0;
pub const WIDGET_H: f32 = 48.0 + 6.0 * 30.0 + 38.0;

pub fn draw_widget(c: &Canvas, a: &App, w: f32, h: f32) {
    let l = look(a);
    c.clear(l.p.panel);
    band(c, a, R::new(0.0, 0.0, w, 48.0), R::new(w * 0.6, 0.0, w * 0.4, 48.0));
    header(c, a, &band_look(a), w, 48.0);
    ledger(c, a, &l, R::new(0.0, 48.0, w, 180.0), 30.0, 14.0, 15.0);
    let fy = h - 38.0;
    c.fill(R::new(0.0, fy, w, 38.0), l.p.bg);
    let line = format!("{}  {}", i18n::prayer(l.lang, a.snap.next), i18n::remaining_phrase(l.lang, a.snap.remaining));
    c.text(&line, R::new(16.0, fy, w - 32.0, 38.0), Ts::new(12.5).bold().rtl(l.rtl).medium(), l.p.ink);
    c.fill(R::new(0.0, h - 2.0, w * a.snap.progress as f32, 2.0), l.p.accent);
    c.stroke(R::new(0.0, 0.0, w, h), l.p.rule, 1.0);
}

// ---- adhan banner -----------------------------------------------------------------------

pub const BANNER_W: f32 = 372.0;
pub const BANNER_H: f32 = 92.0;

/// Close (top corner) and mute (bottom corner) buttons, in window coordinates. They sit
/// on the end side: right in left-to-right languages, left in Arabic.
pub fn banner_buttons(w: f32, rtl: bool) -> (R, R) {
    let close = R::new(w - 30.0, 6.0, 24.0, 24.0);
    let mute = R::new(w - 42.0, BANNER_H - 40.0, 32.0, 32.0);
    let flip = |r: R| if rtl { R::new(w - r.x - r.w, r.y, r.w, r.h) } else { r };
    (flip(close), flip(mute))
}

pub fn draw_banner(c: &Canvas, a: &App, w: f32, h: f32) {
    let l = band_look(a);
    let rtl = l.rtl;
    band(c, a, R::new(0.0, 0.0, w, h), if rtl { R::new(0.0, 0.0, w * 0.38, h) } else { R::new(w * 0.62, 0.0, w * 0.38, h) });
    c.fill(if rtl { R::new(w - 6.0, 0.0, 6.0, h) } else { R::new(0.0, 0.0, 6.0, h) }, SAFFRON);
    let Some(b) = &a.banner else { return };
    // Lay out left to right, then flip rectangles for Arabic.
    let flip = |r: R| if rtl { R::new(w - r.x - r.w, r.y, r.w, r.h) } else { r };
    let time = fmt_hm(b.minute, a.s.hour24);
    let fits = measure(&b.title, name_ts(30.0, rtl)) < w - 190.0;
    let title_ts = if fits { name_ts(30.0, rtl) } else { name_ts(22.0, rtl) };
    let title_ts = if rtl { title_ts.right() } else { title_ts };
    c.text(&b.title, flip(R::new(24.0, 8.0, w - 190.0, 44.0)), title_ts, l.p.ink);
    let time_ts = Ts::new(30.0).bold().display();
    c.text(&time, flip(R::new(w - 172.0, 8.0, 136.0, 44.0)), if rtl { time_ts } else { time_ts.right() }, l.p.accent);
    let sub_ts = Ts::new(12.5).rtl(rtl);
    c.text(&b.sub, flip(R::new(24.0, 52.0, w - 24.0 - 52.0, 30.0)), if rtl { sub_ts.right() } else { sub_ts }, l.p.muted);
    let (close, mute) = banner_buttons(w, rtl);
    // Close: a light cross.
    let (cx, cy, s) = (close.x + close.w / 2.0, close.y + close.h / 2.0, 5.0);
    c.line(cx - s, cy - s, cx + s, cy + s, l.p.muted, 1.6);
    c.line(cx - s, cy + s, cx + s, cy - s, l.p.muted, 1.6);
    if b.sound {
        c.round_fill_a(mute, mute.w / 2.0, l.p.ink, 0.10);
        speaker(c, mute.x + mute.w / 2.0, mute.y + mute.h / 2.0, l.p.ink);
    }
}

/// A small speaker with two sound waves: the mute button.
fn speaker(c: &Canvas, cx: f32, cy: f32, col: Rgb) {
    let x = cx - 7.0;
    c.outline(&[(x, cy - 3.0), (x + 4.0, cy - 3.0), (x + 9.0, cy - 7.5), (x + 9.0, cy + 7.5), (x + 4.0, cy + 3.0), (x, cy + 3.0)], col, 1.0, 1.6);
    for (r, n) in [(4.5f32, 7), (8.5f32, 9)] {
        let pts: Vec<(f32, f32)> = (0..=n).map(|i| { let t = -0.75 + 1.5 * i as f32 / n as f32; (x + 9.0 + r * t.cos(), cy + r * t.sin()) }).collect();
        c.polyline(&pts, col, 1.0, 1.5);
    }
}
