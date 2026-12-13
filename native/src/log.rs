//! Prayer log: which of the five obligatory prayers were marked as prayed, per day.
//! Kept apart from settings in %LOCALAPPDATA%\3ibada\log.json, keyed by day number
//! (`Date::days`), one bit per prayer in `Prayer::OBLIGATORY` order. Nothing leaves the PC.
use crate::model::Prayer;
use std::collections::BTreeMap;

#[derive(Default, Clone, serde::Serialize, serde::Deserialize)]
pub struct Log {
    #[serde(default)]
    pub days: BTreeMap<i64, u8>,
}

pub const ALL5: u8 = 0b1_1111;

/// Bit index of a prayer, or None for Chorouq.
pub fn index(p: Prayer) -> Option<usize> { Prayer::OBLIGATORY.iter().position(|x| *x == p) }

fn path() -> std::path::PathBuf { crate::settings::data_dir().join("log.json") }

impl Log {
    #[cfg(not(test))]
    pub fn load() -> Log {
        std::fs::read_to_string(path()).ok().and_then(|t| serde_json::from_str(t.trim_start_matches('\u{feff}')).ok()).unwrap_or_default()
    }
    #[cfg(test)]
    pub fn load() -> Log { Log::default() }

    pub fn save(&self) {
        if cfg!(test) { return; }
        let _ = std::fs::create_dir_all(crate::settings::data_dir());
        if let Ok(json) = serde_json::to_string(self) {
            let tmp = crate::settings::data_dir().join("log.json.tmp");
            if std::fs::write(&tmp, json).is_ok() { let _ = std::fs::rename(&tmp, path()); }
        }
    }

    pub fn bits(&self, day: i64) -> u8 { self.days.get(&day).copied().unwrap_or(0) }
    pub fn is(&self, day: i64, i: usize) -> bool { self.bits(day) & (1 << i) != 0 }
    pub fn count(&self, day: i64) -> u32 { self.bits(day).count_ones() }

    /// Flip one prayer; returns whether it is now marked.
    pub fn toggle(&mut self, day: i64, i: usize) -> bool {
        let b = self.bits(day) ^ (1 << i);
        if b == 0 { self.days.remove(&day); } else { self.days.insert(day, b); }
        b & (1 << i) != 0
    }

    /// Days in a row with all five prayers marked. Today counts once it is complete;
    /// an unfinished today does not break a run that ended yesterday.
    pub fn streak(&self, today: i64) -> u32 {
        let mut d = if self.bits(today) == ALL5 { today } else { today - 1 };
        let mut n = 0;
        while self.bits(d) == ALL5 { n += 1; d -= 1; }
        n
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toggle_and_count() {
        let mut l = Log::default();
        assert!(l.toggle(100, 0));
        assert!(l.toggle(100, 3));
        assert_eq!(l.count(100), 2);
        assert!(!l.toggle(100, 0));
        assert_eq!(l.count(100), 1);
        assert!(!l.toggle(100, 3));
        assert!(l.days.is_empty());
    }

    #[test]
    fn streak_counts_full_days() {
        let mut l = Log::default();
        for d in 95..=99 { l.days.insert(d, ALL5); }
        l.days.insert(100, 0b0_0111);
        assert_eq!(l.streak(100), 5, "unfinished today keeps yesterday's run");
        l.days.insert(100, ALL5);
        assert_eq!(l.streak(100), 6);
        l.days.insert(97, 0b0_1111);
        assert_eq!(l.streak(100), 3);
        assert_eq!(l.streak(200), 0);
    }

    #[test]
    fn index_skips_chorouq() {
        assert_eq!(index(Prayer::Fajr), Some(0));
        assert_eq!(index(Prayer::Chorouq), None);
        assert_eq!(index(Prayer::Isha), Some(4));
    }
}
