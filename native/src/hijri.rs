//! Arithmetic (tabular) Hijri calendar. Used only as a fallback: the official
//! Moroccan date comes from the Habous moon-sighting announcements.
use crate::model::Hijri;
use crate::time::Date;

pub fn from_gregorian(date: Date, day_adjust: i64) -> Hijri {
    // Kuwaiti algorithm on the integer Julian day number.
    let jd = date.days() + day_adjust + 2_440_588;
    let mut l = jd - 1_948_440 + 10_632;
    let n = (l - 1) / 10_631;
    l = l - 10_631 * n + 354;
    let j = ((10_985 - l) / 5_316) * ((50 * l) / 17_719) + (l / 5_670) * ((43 * l) / 15_238);
    l = l - ((30 - j) / 15) * ((17_719 * j) / 50) - (j / 16) * ((15_238 * j) / 43) + 29;
    let m = (24 * l) / 709;
    let d = l - (709 * m) / 24;
    let y = 30 * n + j - 30;
    Hijri { day: d.clamp(1, 30) as u8, month: m.clamp(1, 12) as u8, year: y as i32, uncertain: false }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_dates() {
        // 1 Ramadan 1445 AH began on 2024-03-11 (tabular calendar agrees within a day).
        let h = from_gregorian(Date::new(2024, 3, 11), 0);
        assert_eq!((h.year, h.month), (1445, 9));
        assert!(h.day <= 2);
        // Epoch sanity: 2000-01-01 is about 24 Ramadan 1420.
        let h = from_gregorian(Date::new(2000, 1, 1), 0);
        assert_eq!((h.year, h.month), (1420, 9));
    }
}
