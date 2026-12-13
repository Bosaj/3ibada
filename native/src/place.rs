//! Where the taskbar pill goes on a horizontal taskbar.
//!
//! Taskbars differ a lot: icons on the left or in the centre, small or large buttons,
//! the weather button on either end, and the clock on the left in right-to-left
//! Windows. All positions here are measured as a distance from the clock side of the
//! bar, so one routine handles every layout.

use crate::model::PillPlace;

/// One horizontal taskbar, in screen pixels.
pub struct Bar {
    /// Edge of the clock cluster (tray, plus the weather button when it sits next to it).
    pub clock: i32,
    /// The other end of the bar.
    pub start: i32,
    /// Spans taken by taskbar buttons: Start, search, apps, weather.
    pub busy: Vec<(i32, i32)>,
}

impl Bar {
    fn mirrored(&self) -> bool { self.clock < self.start }
    fn len(&self) -> i32 { (self.start - self.clock).abs() }
    /// Screen x to distance from the clock edge.
    fn dist(&self, x: i32) -> i32 { if self.mirrored() { x - self.clock } else { self.clock - x } }

    /// Free spans, as (near, far) distances from the clock edge, nearest first.
    pub fn gaps(&self, pad: i32) -> Vec<(i32, i32)> {
        let len = self.len();
        let mut taken: Vec<(i32, i32)> = self.busy.iter()
            .map(|&(a, b)| { let (p, q) = (self.dist(a), self.dist(b)); (p.min(q) - pad, p.max(q) + pad) })
            .filter(|&(a, b)| b > 0 && a < len)
            .collect();
        taken.sort();
        let mut out = Vec::new();
        let mut at = 0;
        for (a, b) in taken {
            if a > at { out.push((at, a)); }
            at = at.max(b);
        }
        if at < len { out.push((at, len)); }
        out
    }

    /// Screen x of a pill `w` wide whose clock-side edge is `d` from the clock edge.
    fn x_at(&self, d: i32, w: i32) -> i32 { if self.mirrored() { self.clock + d } else { self.clock - d - w } }
}

/// Pick the pill's screen x and which of `widths` (widest first) to use.
/// `off` is the user's extra distance, in pixels.
pub fn place(bar: &Bar, how: PillPlace, widths: &[i32], off: i32, pad: i32) -> (i32, usize) {
    let last = widths.len().saturating_sub(1);
    let w0 = widths.first().copied().unwrap_or(0);
    match how {
        // Fixed next to the clock, whatever is there.
        PillPlace::Clock => (bar.x_at(off, w0), 0),
        // The free span nearest the Start end of the bar.
        PillPlace::Start => {
            let gaps = bar.gaps(pad);
            for (lvl, &w) in widths.iter().enumerate() {
                if let Some(&(_, far)) = gaps.iter().rev().find(|(n, f)| f - n >= w + off) {
                    return (bar.x_at(far - w - off, w), lvl);
                }
            }
            (bar.x_at(off, widths[last]), last)
        }
        // The free span nearest the clock that fits; a shorter pill when room is tight.
        PillPlace::Auto => {
            let gaps = bar.gaps(pad);
            for (lvl, &w) in widths.iter().enumerate() {
                if let Some(&(near, _)) = gaps.iter().find(|(n, f)| f - n >= w + off) {
                    return (bar.x_at(near + off, w), lvl);
                }
            }
            (bar.x_at(off, widths[last]), last)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const W: [i32; 3] = [240, 150, 80];

    #[test]
    fn left_aligned_icons_go_beside_the_clock() {
        // Windows 11, icons on the left, weather next to the tray (this PC).
        let bar = Bar { clock: 1926, start: 0, busy: vec![(0, 60), (60, 420)] };
        assert_eq!(place(&bar, PillPlace::Auto, &W, 8, 6), (1926 - 8 - 240, 0));
        // Start end: right after the last app button.
        assert_eq!(place(&bar, PillPlace::Start, &W, 8, 6), (426 + 8, 0));
    }

    #[test]
    fn centred_icons_with_weather_on_the_left() {
        let bar = Bar { clock: 2172, start: 0, busy: vec![(0, 228), (1100, 1460)] };
        assert_eq!(place(&bar, PillPlace::Auto, &W, 8, 6).0, 2172 - 8 - 240);
        // Start end: just after the weather button.
        assert_eq!(place(&bar, PillPlace::Start, &W, 8, 6).0, 228 + 6 + 8);
    }

    #[test]
    fn crowded_bar_shrinks_then_moves() {
        // Apps fill the bar up to 120 px from the clock: only the 80 px pill fits there.
        let bar = Bar { clock: 2000, start: 0, busy: vec![(0, 1880)] };
        assert_eq!(place(&bar, PillPlace::Auto, &W, 8, 6), (2000 - 8 - 80, 2));
        // No room at all: the smallest pill, next to the clock.
        let full = Bar { clock: 2000, start: 0, busy: vec![(0, 1990)] };
        assert_eq!(place(&full, PillPlace::Auto, &W, 8, 6), (2000 - 8 - 80, 2));
    }

    #[test]
    fn auto_skips_a_full_span_for_a_free_one() {
        // Centred apps reach close to the tray; the left half is empty.
        let bar = Bar { clock: 2000, start: 0, busy: vec![(700, 1950)] };
        let (x, lvl) = place(&bar, PillPlace::Auto, &W, 0, 6);
        assert_eq!(lvl, 0);
        assert_eq!(x, 700 - 6 - 240);
    }

    #[test]
    fn right_to_left_windows_mirrors() {
        // Arabic Windows: tray on the left, Start on the right.
        let bar = Bar { clock: 388, start: 2560, busy: vec![(2140, 2560)] };
        assert_eq!(place(&bar, PillPlace::Auto, &W, 8, 6), (388 + 8, 0));
        assert_eq!(place(&bar, PillPlace::Clock, &W, 20, 6), (408, 0));
        assert_eq!(place(&bar, PillPlace::Start, &W, 8, 6).0, 2140 - 6 - 8 - 240);
    }

    #[test]
    fn gaps_merge_and_clip() {
        let bar = Bar { clock: 1000, start: 0, busy: vec![(100, 300), (280, 500), (-50, 20)] };
        assert_eq!(bar.gaps(0), vec![(0, 500), (900, 980)]);
    }
}
