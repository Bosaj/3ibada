//! Tiny calendar maths. No chrono: a Date is three integers and a day count.
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Hash, Serialize, Deserialize)]
pub struct Date {
    pub y: i32,
    pub m: u8,
    pub d: u8,
}

impl Date {
    pub fn new(y: i32, m: u8, d: u8) -> Date { Date { y, m, d } }

    /// Days since 1970-01-01 (proleptic Gregorian, Howard Hinnant's algorithm).
    pub fn days(self) -> i64 {
        let y = if self.m <= 2 { self.y as i64 - 1 } else { self.y as i64 };
        let era = y.div_euclid(400);
        let yoe = y - era * 400;
        let mp = (self.m as i64 + 9) % 12;
        let doy = (153 * mp + 2) / 5 + self.d as i64 - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        era * 146097 + doe - 719468
    }

    pub fn from_days(z: i64) -> Date {
        let z = z + 719468;
        let era = z.div_euclid(146097);
        let doe = z - era * 146097;
        let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
        let y = yoe + era * 400;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let d = (doy - (153 * mp + 2) / 5 + 1) as u8;
        let m = if mp < 10 { mp + 3 } else { mp - 9 } as u8;
        Date { y: (if m <= 2 { y + 1 } else { y }) as i32, m, d }
    }

    pub fn add(self, n: i64) -> Date { Date::from_days(self.days() + n) }

    pub fn days_in_month(y: i32, m: u8) -> u8 {
        match m {
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            4 | 6 | 9 | 11 => 30,
            _ => if (y % 4 == 0 && y % 100 != 0) || y % 400 == 0 { 29 } else { 28 },
        }
    }

    /// 0 = Monday ... 6 = Sunday.
    pub fn weekday(self) -> u8 { ((self.days() + 3).rem_euclid(7)) as u8 }

    pub fn parse_iso(s: &str) -> Option<Date> {
        let mut it = s.trim().split('-');
        let y = it.next()?.parse().ok()?;
        let m = it.next()?.parse().ok()?;
        let d = it.next()?.parse().ok()?;
        if !(1..=12).contains(&m) || d < 1 || d > 31 { return None; }
        Some(Date { y, m, d })
    }
}

/// Local wall-clock instant, supplied by the platform layer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Now {
    pub date: Date,
    /// Seconds after local midnight.
    pub secs: u32,
}

impl Now {
    /// Seconds on a continuous local-time axis, comparable with `instant`.
    pub fn abs(self) -> i64 { self.date.days() * 86400 + self.secs as i64 }
}

pub fn instant(date: Date, minute_of_day: u16) -> i64 { date.days() * 86400 + minute_of_day as i64 * 60 }

pub fn fmt_hm(min: u16, hour24: bool) -> String {
    let (h, m) = (min / 60, min % 60);
    if hour24 {
        format!("{:02}:{:02}", h, m)
    } else {
        let h12 = if h % 12 == 0 { 12 } else { h % 12 };
        format!("{}:{:02} {}", h12, m, if h < 12 { "AM" } else { "PM" })
    }
}

pub fn parse_hm(raw: &str) -> Option<u16> {
    let s = raw.trim();
    let colon = s.find(':')?;
    let h: u16 = s[..colon].trim().parse().ok()?;
    let rest = &s[colon + 1..];
    let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).take(2).collect();
    let m: u16 = digits.parse().ok()?;
    Some(h.min(23) * 60 + m.min(59))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_days() {
        for z in [-1000, 0, 19000, 20_788, 60_000] {
            assert_eq!(Date::from_days(z).days(), z);
        }
        assert_eq!(Date::new(1970, 1, 1).days(), 0);
        assert_eq!(Date::new(2026, 11, 30).add(1), Date::new(2026, 12, 1));
    }

    #[test]
    fn weekday_known() {
        assert_eq!(Date::new(2026, 11, 30).weekday(), 0); // Monday
        assert_eq!(Date::new(2024, 2, 29).weekday(), 3); // Thursday
    }

    #[test]
    fn hm_parse_and_format() {
        assert_eq!(parse_hm("05:42 (+00)"), Some(342));
        assert_eq!(parse_hm("5:07"), Some(307));
        assert_eq!(fmt_hm(13 * 60 + 5, true), "13:05");
        assert_eq!(fmt_hm(0, false), "12:00 AM");
    }
}
