//! Next-prayer state machine.
use crate::model::*;
use crate::time::{instant, Now};

#[derive(Clone, Copy, Debug)]
pub struct Snapshot {
    pub current: Prayer,
    pub next: Prayer,
    pub next_minute: u16,
    pub next_abs: i64,
    pub remaining: i64,
    pub progress: f64,
}

pub fn evaluate(now: Now, today: &Day, tomorrow: &Day) -> Snapshot {
    let n = now.abs();
    let mut prev = instant(today.date.add(-1), today.time(Prayer::Isha));
    let mut current = Prayer::Isha;
    for p in Prayer::OBLIGATORY {
        let at = instant(today.date, today.time(p));
        if at > n {
            return build(n, current, prev, p, today.time(p), at);
        }
        prev = at;
        current = p;
    }
    let fajr = instant(tomorrow.date, tomorrow.time(Prayer::Fajr));
    build(n, Prayer::Isha, instant(today.date, today.time(Prayer::Isha)), Prayer::Fajr, tomorrow.time(Prayer::Fajr), fajr)
}

fn build(now: i64, current: Prayer, prev: i64, next: Prayer, minute: u16, at: i64) -> Snapshot {
    let window = ((at - prev).max(1)) as f64;
    let elapsed = ((now - prev) as f64).clamp(0.0, window);
    Snapshot { current, next, next_minute: minute, next_abs: at, remaining: (at - now).max(0), progress: (elapsed / window).clamp(0.0, 1.0) }
}

/// "-01h 12m" or "-12m"; with seconds "-01:12:09".
pub fn fmt_remaining(secs: i64, with_seconds: bool) -> String {
    let s = secs.max(0);
    let (h, m, sec) = (s / 3600, (s % 3600) / 60, s % 60);
    if with_seconds {
        format!("-{:02}:{:02}:{:02}", h, m, sec)
    } else if h > 0 {
        format!("-{:02}h {:02}m", h, m)
    } else {
        format!("-{:02}m", m)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::time::Date;

    fn day(date: Date) -> Day {
        Day {
            date,
            t: [5 * 60, 7 * 60, 13 * 60, 16 * 60 + 30, 19 * 60, 20 * 60 + 30],
            hijri: Hijri { day: 1, month: 1, year: 1448, uncertain: false },
            source: Source::Offline,
        }
    }

    #[test]
    fn picks_next_prayer_today() {
        let d = Date::new(2026, 11, 30);
        let s = evaluate(Now { date: d, secs: 14 * 3600 }, &day(d), &day(d.add(1)));
        assert_eq!(s.next, Prayer::Asr);
        assert_eq!(s.current, Prayer::Dhuhr);
        assert_eq!(s.remaining, 2 * 3600 + 30 * 60);
    }

    #[test]
    fn rolls_to_tomorrow_fajr_after_isha() {
        let d = Date::new(2026, 11, 30);
        let s = evaluate(Now { date: d, secs: 22 * 3600 }, &day(d), &day(d.add(1)));
        assert_eq!(s.next, Prayer::Fajr);
        assert_eq!(s.remaining, 7 * 3600);
    }

    #[test]
    fn before_fajr_uses_yesterdays_isha_window() {
        let d = Date::new(2026, 11, 30);
        let s = evaluate(Now { date: d, secs: 3 * 3600 }, &day(d), &day(d.add(1)));
        assert_eq!(s.next, Prayer::Fajr);
        assert!(s.progress > 0.0 && s.progress < 1.0);
    }

    #[test]
    fn formats() {
        assert_eq!(fmt_remaining(4320, false), "-01h 12m");
        assert_eq!(fmt_remaining(59, false), "-00m");
        assert_eq!(fmt_remaining(3_725, true), "-01:02:05");
    }
}
