//! Tiered schedule source: disk cache, Habous, AlAdhan, then the offline engine.
//! Network access is injected so this module stays pure and testable.
use crate::habous::HijriEntry;
use crate::model::*;
use crate::{aladhan, astro, habous};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// Latest Habous moon-sighting announcements, shared by every month.
pub const HIJRI_FILE: &str = "habous_hijri.js";
/// A new Hijri month is announced on the evening of the 29th, so check often.
const HIJRI_MAX_AGE_SECS: u64 = 6 * 3600;
/// How long to wait before asking Habous again for a month it has not published yet.
const PROVISIONAL_RETRY_SECS: i64 = 3 * 3600;

/// True when these days are the final source for the place: Habous for a Moroccan city,
/// anything for the rest of the world. AlAdhan or offline times for Morocco are a stopgap.
pub fn official(loc: &Location, days: &[Day]) -> bool {
    !loc.morocco || days.first().is_some_and(|d| d.source == Source::Habous)
}

fn unix_now() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64)
}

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
    /// Moroccan months held with stopgap times because Habous had not published them:
    /// cache key to the unix time of the last try.
    provisional: HashMap<String, i64>,
    hijri: Vec<HijriEntry>,
}

impl Store {
    pub fn new(dir: PathBuf) -> Store {
        let _ = std::fs::create_dir_all(&dir);
        // Older versions kept one frozen copy of the announcements per month.
        if let Ok(rd) = std::fs::read_dir(&dir) {
            for e in rd.flatten() {
                let n = e.file_name().to_string_lossy().into_owned();
                if n.starts_with("habous_hijri_") && n.ends_with(".js") { let _ = std::fs::remove_file(e.path()); }
            }
        }
        let mut s = Store { dir, mem: HashMap::new(), provisional: HashMap::new(), hijri: Vec::new() };
        s.reload_hijri();
        s
    }

    pub fn dir(&self) -> &Path { &self.dir }

    /// Re-read the announcements file written by `refresh_hijri`.
    pub fn reload_hijri(&mut self) {
        self.hijri = std::fs::read_to_string(self.dir.join(HIJRI_FILE)).map(|s| habous::parse_hijri(&s)).unwrap_or_default();
    }

    /// The announcements are missing or old enough that a new month may have been announced.
    pub fn hijri_stale(&self) -> bool {
        std::fs::metadata(self.dir.join(HIJRI_FILE))
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.elapsed().ok())
            .is_none_or(|age| age.as_secs() >= HIJRI_MAX_AGE_SECS)
    }

    /// Memory or disk hit, without offsets. No network.
    pub fn cached(&mut self, loc: &Location, y: i32, m: u8) -> Option<Vec<Day>> {
        let key = cache_key(loc, y, m);
        if let Some(v) = self.mem.get(&key) { return Some(v.clone()); }
        let text = std::fs::read_to_string(self.dir.join(format!("{key}.json"))).ok()?;
        let days: Vec<Day> = serde_json::from_str(&text).ok()?;
        if days.is_empty() { return None; }
        // Older versions saved stopgap times for Morocco as if final: use them, but ask Habous again.
        if !official(loc, &days) { self.provisional.entry(key.clone()).or_insert(0); }
        self.mem.insert(key, days.clone());
        Some(days)
    }

    pub fn insert(&mut self, loc: &Location, y: i32, m: u8, days: Vec<Day>) { self.insert_at(loc, y, m, days, unix_now()) }

    fn insert_at(&mut self, loc: &Location, y: i32, m: u8, days: Vec<Day>, now: i64) {
        let key = cache_key(loc, y, m);
        if official(loc, &days) { self.provisional.remove(&key); } else { self.provisional.insert(key.clone(), now); }
        self.mem.insert(key, days);
    }

    /// Final month view: cache if present, otherwise the offline engine. Offsets applied, and in
    /// Morocco the Hijri date follows the latest moon-sighting announcement.
    pub fn month(&mut self, loc: &Location, y: i32, m: u8, pc_offset_min: Option<i32>) -> Vec<Day> {
        let base = self.cached(loc, y, m).unwrap_or_else(|| offline_month(loc, y, m, pc_offset_min));
        let hijri: &[HijriEntry] = if loc.morocco { &self.hijri } else { &[] };
        // Habous publishes one timetable, with the majority Asr. For a user who follows the
        // Hanafi school, move Asr later by the gap the astronomical formulas give for that day.
        let hanafi = (loc.asr_hanafi).then(|| {
            let std = Location { asr_hanafi: false, offsets: [0; PRAYERS], ..loc.clone() };
            let han = Location { asr_hanafi: true, ..std.clone() };
            (std, han)
        });
        base.into_iter()
            .map(|mut d| {
                if let Some(h) = habous::resolve_hijri(d.date, hijri) { d.hijri = h; }
                if let (Some((std, han)), Source::Habous) = (&hanafi, d.source) {
                    let a = Prayer::Asr.idx();
                    let gap = astro::calculate_day(d.date, han, pc_offset_min).t[a] as i32 - astro::calculate_day(d.date, std, pc_offset_min).t[a] as i32;
                    d.t[a] = (d.t[a] as i32 + gap).clamp(0, 1439) as u16;
                }
                d.with_offsets(&loc.offsets)
            })
            .collect()
    }

    pub fn needs_network(&mut self, loc: &Location, y: i32, m: u8) -> bool { self.needs_network_at(loc, y, m, unix_now()) }

    fn needs_network_at(&mut self, loc: &Location, y: i32, m: u8, now: i64) -> bool {
        if self.cached(loc, y, m).is_none() { return true; }
        self.provisional.get(&cache_key(loc, y, m)).is_some_and(|&t| now - t >= PROVISIONAL_RETRY_SECS)
    }
}

/// Download the latest moon-sighting announcements. Keeps the old file when the answer is unusable.
pub fn refresh_hijri(dir: &Path, get: &dyn Fn(&str) -> Option<String>) -> Option<String> {
    let body = get(&habous::hijri_url())?;
    if habous::parse_hijri(&body).is_empty() { return None; }
    let _ = std::fs::write(dir.join(HIJRI_FILE), &body);
    Some(body)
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
        let month_js = std::fs::read_to_string(&raw_path).ok().filter(|s| !s.trim().is_empty()).or_else(|| {
            let body = get(&habous::month_url(y, m))?;
            let _ = std::fs::write(&raw_path, &body);
            Some(body)
        });
        if let Some(js) = month_js {
            let hijri_js = std::fs::read_to_string(dir.join(HIJRI_FILE)).ok().filter(|s| !s.trim().is_empty()).or_else(|| refresh_hijri(dir, get));
            days = habous::parse_month(&js, loc.code, hijri_js.as_deref());
        }
    }

    if days.is_empty() {
        if let Some(body) = get(&aladhan::calendar_url(loc, y, m)) {
            days = aladhan::parse_calendar(&body);
        }
    }

    // Stopgap times for Morocco stay in memory only, so Habous is asked again later.
    if !days.is_empty() && official(loc, &days) {
        if let Ok(json) = serde_json::to_string(&days) {
            let _ = std::fs::write(dir.join(format!("{}.json", cache_key(loc, y, m))), json);
        }
    }
    days
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::time::Date;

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

    const ALADHAN_MAR: &str = r#"{"data":[{"timings":{"Fajr":"05:00","Sunrise":"06:30","Dhuhr":"12:30","Asr":"15:30","Maghrib":"18:00","Isha":"19:30"},"date":{"gregorian":{"day":"01","month":{"number":3},"year":"2026"},"hijri":{"day":"12","month":{"number":9},"year":"1447"}}}]}"#;

    fn temp_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("ibada_test_{tag}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::create_dir_all(&dir);
        dir
    }

    #[test]
    fn morocco_stopgap_is_not_saved_and_is_retried() {
        let dir = temp_dir("stopgap");
        let loc = Location::default(); // Casablanca, Habous
        // Habous has not published the month yet; AlAdhan answers.
        let get = |u: &str| if u.contains("aladhan") { Some(ALADHAN_MAR.to_string()) } else { None };
        let days = fetch_month(&dir, &loc, 2026, 3, &get);
        assert_eq!(days.len(), 1);
        assert!(!official(&loc, &days));
        assert!(!dir.join(format!("{}.json", cache_key(&loc, 2026, 3))).exists());

        let mut store = Store::new(dir.clone());
        store.insert_at(&loc, 2026, 3, days, 1_000);
        assert!(!store.needs_network_at(&loc, 2026, 3, 1_000 + 60));
        assert!(store.needs_network_at(&loc, 2026, 3, 1_000 + PROVISIONAL_RETRY_SECS));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn old_stopgap_cache_on_disk_is_retried() {
        let dir = temp_dir("oldcache");
        let loc = Location::default();
        let days = aladhan::parse_calendar(ALADHAN_MAR);
        std::fs::write(dir.join(format!("{}.json", cache_key(&loc, 2026, 3))), serde_json::to_string(&days).unwrap()).unwrap();
        let mut store = Store::new(dir.clone());
        assert!(store.cached(&loc, 2026, 3).is_some());
        assert!(store.needs_network(&loc, 2026, 3));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn hanafi_moves_ministry_asr_later() {
        let dir = temp_dir("hanafi");
        let loc = Location::default();
        let js = r#"var data = {"annee":2026,"mois":12,"villes":[{"c":58,"h":[["05:43","07:13","12:25","15:04","17:27","18:45"]]}]};"#;
        let days = habous::parse_month(js, 58, None);
        let mut store = Store::new(dir.clone());
        store.insert(&loc, 2026, 12, days.clone());
        let std = store.month(&loc, 2026, 12, None)[0];
        let han_loc = Location { asr_hanafi: true, ..loc.clone() };
        store.insert(&han_loc, 2026, 12, days);
        let han = store.month(&han_loc, 2026, 12, None)[0];
        let a = Prayer::Asr.idx();
        assert_eq!(std.t[a], 15 * 60 + 4); // the Ministry's own time
        let gap = han.t[a] as i32 - std.t[a] as i32;
        assert!((20..=90).contains(&gap), "Hanafi Asr gap {gap} min");
        // Only Asr moves.
        for i in [0, 1, 2, 4, 5] { assert_eq!(std.t[i], han.t[i]); }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn month_follows_latest_moon_sighting() {
        let dir = temp_dir("hijri");
        let loc = Location::default();
        std::fs::write(dir.join("habous_hijri_2026_11.js"), "old").unwrap();
        let mut store = Store::new(dir.clone());
        assert!(!dir.join("habous_hijri_2026_11.js").exists());
        assert!(store.hijri_stale());
        // Before the announcement the arithmetic date is used.
        let before = store.month(&loc, 2026, 12, None);
        // Rajab 1448 announced to start on 11 December 2026.
        let get = |_: &str| Some("var h=[{debut:'2026-11-11',mois:6,annee:1448,duree:30},{debut:'2026-12-11',mois:7,annee:1448,duree:null}];".to_string());
        assert!(refresh_hijri(&dir, &get).is_some());
        assert!(!store.hijri_stale());
        store.reload_hijri();
        let after = store.month(&loc, 2026, 12, None);
        let d18 = after.iter().find(|d| d.date == Date::new(2026, 12, 18)).unwrap();
        assert_eq!((d18.hijri.day, d18.hijri.month, d18.hijri.year), (8, 7, 1448));
        let d10 = after.iter().find(|d| d.date == Date::new(2026, 12, 10)).unwrap();
        assert_eq!((d10.hijri.day, d10.hijri.month), (30, 6));
        assert_eq!(before.len(), after.len());
        // A garbage answer keeps the good file.
        assert!(refresh_hijri(&dir, &|_: &str| Some("<html>error</html>".to_string())).is_none());
        store.reload_hijri();
        assert_eq!(store.month(&loc, 2026, 12, None)[17].hijri.day, 8);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
