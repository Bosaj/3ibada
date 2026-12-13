//! Motion for the immediate-mode Studio.
//!
//! Each animated quantity is a track keyed by a hash of where it is drawn. `to` moves a
//! track toward a new target and retargets from the current value if the target
//! changes mid-flight, so rapid hovers and toggles never jump or restart. `kick` starts a
//! one-shot 0 to 1 progress (tab entrance, a count bump) that `pulse` reads back.
//!
//! The Studio repaints at ~60 fps only while some track is still moving; when every
//! track has settled the frame timer stops, so idle cost stays zero. With Windows
//! animations turned off (Settings > Accessibility > Visual effects) every track snaps.
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};

struct Track { from: f32, to: f32, start: f64, dur: f32, curve: Curve }

#[derive(Clone, Copy)]
enum Curve { Out, Back }

thread_local! {
    static TRACKS: RefCell<HashMap<u64, Track>> = RefCell::new(HashMap::new());
    static LIVE: Cell<bool> = const { Cell::new(false) };
    static REDUCED: Cell<bool> = const { Cell::new(false) };
    static NOW: Cell<f64> = const { Cell::new(0.0) };
}

pub fn key(h: impl Hash) -> u64 { let mut s = DefaultHasher::new(); h.hash(&mut s); s.finish() }

/// Strong ease-out: quick to respond, long gentle settle (cubic-bezier(.23,1,.32,1)-like).
fn ease_out(t: f32) -> f32 { 1.0 - (1.0 - t).powi(4) }
/// Ease-out with a small overshoot, for things that "pop" (checks, counters).
fn ease_back(t: f32) -> f32 { let c = 1.70158 * 1.2; let u = t - 1.0; 1.0 + (c + 1.0) * u * u * u + c * u * u }

fn clock() -> f64 { unsafe { windows::Win32::System::SystemInformation::GetTickCount64() as f64 } }

fn sample(t: &Track, now: f64) -> (f32, bool) {
    if t.dur <= 0.0 { return (t.to, true); }
    let p = (((now - t.start) as f32) / t.dur).clamp(0.0, 1.0);
    let e = match t.curve { Curve::Out => ease_out(p), Curve::Back => ease_back(p) };
    (t.from + (t.to - t.from) * e, p >= 1.0)
}

/// Call once before drawing a frame.
pub fn begin_frame() {
    LIVE.set(false);
    NOW.set(clock());
    REDUCED.set(!crate::win::animations_enabled());
    TRACKS.with(|m| {
        let mut m = m.borrow_mut();
        if m.len() > 600 {
            let now = NOW.get();
            m.retain(|_, t| !sample(t, now).1);
        }
    });
}

/// True when something moved this frame and another frame is needed.
pub fn live() -> bool { LIVE.get() }

/// The current value of a track heading for `target` over `ms`. A new track starts at
/// its target (nothing animates on first sight).
pub fn to(k: u64, target: f32, ms: f32) -> f32 {
    let now = NOW.get();
    let reduced = REDUCED.get();
    TRACKS.with(|m| {
        let mut m = m.borrow_mut();
        let t = m.entry(k).or_insert(Track { from: target, to: target, start: now, dur: 0.0, curve: Curve::Out });
        if (t.to - target).abs() > 1e-4 {
            let (cur, _) = sample(t, now);
            *t = Track { from: cur, to: target, start: now, dur: if reduced { 0.0 } else { ms }, curve: Curve::Out };
        }
        let (v, done) = sample(t, now);
        if !done { LIVE.set(true); }
        v
    })
}

/// Start a one-shot progress from 0 to 1 (restarting it if it is running).
pub fn kick(k: u64, ms: f32) { kick_curve(k, ms, Curve::Out) }
/// Same, with a small overshoot.
pub fn pop(k: u64, ms: f32) { kick_curve(k, ms, Curve::Back) }

fn kick_curve(k: u64, ms: f32, curve: Curve) {
    let now = clock();
    let dur = if crate::win::animations_enabled() { ms } else { 0.0 };
    TRACKS.with(|m| { m.borrow_mut().insert(k, Track { from: 0.0, to: 1.0, start: now, dur, curve }); });
}

/// Progress of a kicked track, delayed by `delay` ms (for staggered entrances). 1 when
/// it was never kicked or has finished.
pub fn pulse(k: u64, delay: f32) -> f32 {
    let now = NOW.get();
    TRACKS.with(|m| {
        let m = m.borrow();
        let Some(t) = m.get(&k) else { return 1.0 };
        if t.dur <= 0.0 { return 1.0; }
        let shifted = Track { from: t.from, to: t.to, start: t.start + delay as f64, dur: t.dur, curve: t.curve };
        let (v, done) = sample(&shifted, now);
        if !done { LIVE.set(true); }
        if now < shifted.start { 0.0 } else { v }
    })
}
