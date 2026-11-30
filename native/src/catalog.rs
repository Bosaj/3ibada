//! City search over the 190 official Habous cities plus a few world presets.
use crate::cities::{City, CITIES, WORLD};
use crate::model::*;

/// Lowercase, strip Latin accents, unify Arabic letter variants, drop separators.
pub fn norm(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.trim().chars().flat_map(|c| c.to_lowercase()) {
        let c = match ch {
            'à' | 'á' | 'â' | 'ä' | 'ã' => 'a',
            'è' | 'é' | 'ê' | 'ë' => 'e',
            'ì' | 'í' | 'î' | 'ï' => 'i',
            'ò' | 'ó' | 'ô' | 'ö' => 'o',
            'ù' | 'ú' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            'أ' | 'إ' | 'آ' | 'ٱ' => 'ا',
            'ة' => 'ه',
            'ى' | 'ئ' => 'ي',
            'ؤ' => 'و',
            '\u{064B}'..='\u{065F}' => continue, // Arabic diacritics
            '-' | '\'' | '’' | ' ' | '_' => continue,
            other => other,
        };
        out.push(c);
    }
    out
}

pub fn search(query: &str) -> Vec<&'static City> {
    let q = norm(query);
    if q.is_empty() { return CITIES.iter().collect(); }
    let mut hits: Vec<(u8, &City)> = CITIES
        .iter()
        .filter_map(|c| {
            let (ar, la, re) = (norm(c.ar), norm(c.name), norm(c.region));
            let score = if la == q || ar == q { 0 }
                else if la.starts_with(&q) || ar.starts_with(&q) { 1 }
                else if la.contains(&q) || ar.contains(&q) { 2 }
                else if re.contains(&q) { 3 }
                else { return None };
            Some((score, c))
        })
        .collect();
    hits.sort_by_key(|(s, c)| (*s, c.code));
    hits.into_iter().map(|(_, c)| c).collect()
}

pub fn search_world(query: &str) -> Vec<Location> {
    let q = norm(query);
    WORLD
        .iter()
        .filter(|w| q.is_empty() || norm(w.name).contains(&q) || norm(w.ar).contains(&q) || norm(w.country).contains(&q))
        .map(|w| Location {
            morocco: false, code: 0, name: w.name.into(), name_ar: w.ar.into(), country: w.country.into(),
            lat: w.lat, lon: w.lon, utc_min: Some(w.utc_min), method: w.method, asr_hanafi: false, offsets: [0; PRAYERS],
        })
        .collect()
}

pub fn city_location(c: &City, keep: &Location) -> Location {
    Location {
        morocco: true, code: c.code, name: c.name.into(), name_ar: c.ar.into(), country: "Morocco".into(),
        lat: c.lat, lon: c.lon, utc_min: None, method: Method::MoroccoHabous, asr_hanafi: keep.asr_hanafi, offsets: keep.offsets,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_is_complete() {
        assert_eq!(CITIES.len(), 190);
        let mut codes: Vec<u32> = CITIES.iter().map(|c| c.code).collect();
        codes.sort();
        codes.dedup();
        assert_eq!(codes.len(), 190);
    }

    #[test]
    fn trilingual_search() {
        assert_eq!(search("rabat")[0].code, 1);
        assert_eq!(search("الرباط")[0].code, 1);
        assert_eq!(search("khemisset")[0].code, 2);
        assert_eq!(search("Tétouan")[0].code, 15);
        assert!(search("zzzz").is_empty());
    }
}
