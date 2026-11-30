//! Tiered schedule source: disk cache, Habous, AlAdhan, then the offline engine.
//! Network access is injected so this module stays pure and testable.
use crate::model::*;
use crate::{aladhan, astro, habous};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

pub fn cache_key(loc: &Location, y: i32, m: u8) -> String {
    if loc.morocco {
        format!("ma_habous_{}_{y:04}_{m:02}", loc.code)
    } else {
        format!("global_{:.3}_{:.3}_m{}_s{}_{y:04}_{m:02}", loc.lat, loc.lon, loc.method.api_id(), loc.asr_hanafi as u8)
            .replace('-', "n")
            .replace('.', "_")
    }
}

pub struct Store {
    dir: PathBuf,
    mem: HashMap<String, Vec<Day>>,
}

impl Store {
    pub fn new(dir: PathBuf) -> Store {
        let _ = std::fs::create_dir_all(&dir);
        Store { dir, mem: HashMap::new() }
    }

    pub fn dir(&self) -> &Path { &self.dir }

    /// Memory or disk hit, without offsets. No network.
    pub fn cached(&mut self, loc: &Location, y: i32, m: u8) -> Option<Vec<Day>> {
        let key = cache_key(loc, y, m);
        if let Some(v) = self.mem.get(&key) { return Some(v.clone()); }
        let text = std::fs::read_to_string(self.dir.join(format!("{key}.json"))).ok()?;
        let days: Vec<Day> = serde_json::from_str(&text).ok()?;
        if days.is_empty() { return None; }
        self.mem.insert(key, days.clone());
        Some(days)
    }

    pub fn insert(&mut self, loc: &Location, y: i32, m: u8, days: Vec<Day>) {
        self.mem.insert(cache_key(loc, y, m), days);
    }

    /// Final month view: cache if present, otherwise the offline engine. Offsets applied.
    pub fn month(&mut self, loc: &Location, y: i32, m: u8, pc_offset_min: Option<i32>) -> Vec<Day> {
        let base = self.cached(loc, y, m).unwrap_or_else(|| offline_month(loc, y, m, pc_offset_min));
        base.into_iter().map(|d| d.with_offsets(&loc.offsets)).collect()
    }

    pub fn needs_network(&mut self, loc: &Location, y: i32, m: u8) -> bool { self.cached(loc, y, m).is_none() }
}

pub fn offline_month(loc: &Location, y: i32, m: u8, pc_offset_min: Option<i32>) -> Vec<Day> {
    let zero = Location { offsets: [0; PRAYERS], ..loc.clone() };
    (1..=crate::time::Date::days_in_month(y, m))
        .map(|d| astro::calculate_day(crate::time::Date::new(y, m, d), &zero, pc_offset_min))
        .collect()
}

/// Blocking fetch with disk persistence. Runs on a worker thread.
/// `get` returns the response body for a URL, or None on any failure.
pub fn fetch_month(dir: &Path, loc: &Location, y: i32, m: u8, get: &dyn Fn(&str) -> Option<String>) -> Vec<Day> {
    let mut days = Vec::new();

    if loc.morocco {
        // One monthly file serves all 190 cities, so keep the raw payload.
        let raw_path = dir.join(format!("habous_raw_{y:04}_{m:02}.js"));
        let hijri_path = dir.join(format!("habous_hijri_{y:04}_{m:02}.js"));
        let month_js = std::fs::read_to_string(&raw_path).ok().filter(|s| !s.trim().is_empty()).or_else(|| {
            let body = get(&habous::month_url(y, m))?;
            let _ = std::fs::write(&raw_path, &body);
            Some(body)
        });
        if let Some(js) = month_js {
            let hijri_js = std::fs::read_to_string(&hijri_path).ok().filter(|s| !s.trim().is_empty()).or_else(|| {
                let body = get(&habous::hijri_url())?;
                let _ = std::fs::write(&hijri_path, &body);
                Some(body)
            });
            days = habous::parse_month(&js, loc.code, hijri_js.as_deref());
        }
    }

    if days.is_empty() {
        if let Some(body) = get(&aladhan::calendar_url(loc, y, m)) {
            days = aladhan::parse_calendar(&body);
        }
    }

    if !days.is_empty() {
        if let Ok(json) = serde_json::to_string(&days) {
            let _ = std::fs::write(dir.join(format!("{}.json", cache_key(loc, y, m))), json);
        }
    }
    days
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offline_month_has_every_day() {
        let loc = Location::default();
        assert_eq!(offline_month(&loc, 2026, 2, None).len(), 28);
        assert_eq!(offline_month(&loc, 2028, 2, None).len(), 29);
    }

    #[test]
    fn fetch_falls_back_to_aladhan_and_persists() {
        let dir = std::env::temp_dir().join(format!("ibada_test_{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let loc = Location { morocco: false, ..Location::default() };
        let body = r#"{"data":[{"timings":{"Fajr":"05:00","Sunrise":"06:30","Dhuhr":"12:30","Asr":"15:30","Maghrib":"18:00","Isha":"19:30"},"date":{"gregorian":{"day":"01","month":{"number":3},"year":"2026"},"hijri":{"day":"12","month":{"number":9},"year":"1447"}}}]}"#;
        let get = |u: &str| if u.contains("aladhan") { Some(body.to_string()) } else { None };
        let days = fetch_month(&dir, &loc, 2026, 3, &get);
        assert_eq!(days.len(), 1);
        let mut store = Store::new(dir.clone());
        assert!(store.cached(&loc, 2026, 3).is_some());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
