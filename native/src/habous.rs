//! Parser for the Moroccan Ministry of Habous timetable (`horaires-YYYY-MM.js`)
//! and the moon-sighting announcements (`hijri.js`).
use crate::hijri;
use crate::model::*;
use crate::time::{parse_hm, Date};
use serde_json::Value;

pub const BASE_URL: &str = "https://www.habous.gov.ma/data";

pub fn month_url(y: i32, m: u8) -> String { format!("{BASE_URL}/horaires-{y:04}-{m:02}.js") }
pub fn hijri_url() -> String { format!("{BASE_URL}/hijri.js") }

#[derive(Clone, Debug, PartialEq)]
pub struct HijriEntry {
    pub start: Date,
    pub month: u8,
    pub year: i32,
    pub duration: Option<u8>,
}

fn as_int(v: &Value) -> Option<i64> {
    v.as_i64().or_else(|| v.as_str().and_then(|s| s.trim().parse().ok()))
}

/// Parse one city out of a monthly file. Unknown city or malformed payload gives an empty list.
pub fn parse_month(js: &str, code: u32, hijri_js: Option<&str>) -> Vec<Day> {
    let code = if code == 303 { 94 } else { code }; // legacy duplicate code for Tahla
    let (Some(a), Some(b)) = (js.find('{'), js.rfind('}')) else { return vec![] };
    if b <= a { return vec![]; }
    let Ok(root) = serde_json::from_str::<Value>(&js[a..=b]) else { return vec![] };
    let (Some(year), Some(month)) = (as_int(&root["annee"]), as_int(&root["mois"])) else { return vec![] };
    let (year, month) = (year as i32, month as u8);
    let Some(villes) = root["villes"].as_array() else { return vec![] };

    let announcements = hijri_js.map(parse_hijri).unwrap_or_default();

    for ville in villes {
        if as_int(&ville["c"]) != Some(code as i64) { continue; }
        let Some(rows) = ville["h"].as_array() else { return vec![] };
        let dim = Date::days_in_month(year, month) as usize;
        let mut out = Vec::with_capacity(dim);
        for (i, row) in rows.iter().take(dim).enumerate() {
            let date = Date::new(year, month, i as u8 + 1);
            let Some(cells) = row.as_array() else { continue };
            if cells.len() < 6 { continue; }
            let mut t = [0u16; PRAYERS];
            for k in 0..PRAYERS {
                t[k] = cells[k].as_str().and_then(parse_hm).unwrap_or(0);
            }
            let h = resolve_hijri(date, &announcements).unwrap_or_else(|| hijri::from_gregorian(date, -1));
            out.push(Day { date, t, hijri: h, source: Source::Habous });
        }
        return out;
    }
    vec![]
}

/// Value following `key` inside `seg`, e.g. `mois: 9,` gives `9`; quotes are stripped.
fn value_after<'a>(seg: &'a str, key: &str) -> Option<&'a str> {
    let i = seg.find(key)?;
    let rest = &seg[i + key.len()..];
    let colon = rest.find(':')?;
    let rest = rest[colon + 1..].trim_start_matches(|c: char| c.is_whitespace() || c == '\'' || c == '"');
    let end = rest.find(|c: char| c == ',' || c == '}' || c == '\'' || c == '"' || c.is_whitespace()).unwrap_or(rest.len());
    Some(&rest[..end])
}

pub fn parse_hijri(js: &str) -> Vec<HijriEntry> {
    let mut out = Vec::new();
    let mut parts = js.split("debut").skip(1);
    while let Some(seg) = parts.next() {
        // `seg` starts right after the word "debut": `: '2026-06-17', mois: 1, annee: 1448, duree: 30 ...`
        let Some(colon) = seg.find(':') else { continue };
        let Some(start) = Date::parse_iso(seg[colon + 1..].trim_start_matches(|c: char| c.is_whitespace() || c == '\'' || c == '"').split(|c: char| c == '\'' || c == '"' || c == ',').next().unwrap_or("")) else { continue };
        let month = value_after(seg, "mois").and_then(|v| v.parse::<u8>().ok());
        let year = value_after(seg, "annee").and_then(|v| v.parse::<i32>().ok());
        let (Some(month), Some(year)) = (month, year) else { continue };
        let duration = match value_after(seg, "duree") {
            Some("null") | None => None,
            Some(v) => v.parse::<u8>().ok(),
        };
        out.push(HijriEntry { start, month, year, duration });
    }
    out
}

pub fn resolve_hijri(date: Date, list: &[HijriEntry]) -> Option<Hijri> {
    for e in list.iter().rev() {
        let offset = date.days() - e.start.days() + 1;
        if offset < 1 { continue; }
        let max = e.duration.unwrap_or(30) as i64;
        if offset > max { return None; }
        let uncertain = e.duration.is_none() && offset == 30;
        return Some(Hijri { day: offset as u8, month: e.month, year: e.year, uncertain });
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    const MONTH: &str = r#"var data = {"annee":2026,"mois":11,"villes":[{"c":58,"h":[["05:56","07:21","12:36","15:23","17:49","19:14"],["05:57","07:22","12:36","15:22","17:48","19:13"]]},{"c":1,"h":[["05:50","07:15","12:30","15:17","17:43","19:08"]]}]};"#;
    const HIJRI: &str = "var h=[{debut:'2026-11-12',mois:5,annee:1448,duree:30},{debut:\"2026-12-12\", mois:6, annee:1448, duree:null}];";

    #[test]
    fn parses_city_rows() {
        let days = parse_month(MONTH, 58, None);
        assert_eq!(days.len(), 2);
        assert_eq!(days[0].t[0], 5 * 60 + 56);
        assert_eq!(days[1].t[5], 19 * 60 + 13);
        assert_eq!(days[0].source, Source::Habous);
        assert!(parse_month(MONTH, 999, None).is_empty());
    }

    #[test]
    fn parses_hijri_announcements() {
        let h = parse_hijri(HIJRI);
        assert_eq!(h.len(), 2);
        assert_eq!(h[0], HijriEntry { start: Date::new(2026, 11, 12), month: 5, year: 1448, duration: Some(30) });
        assert_eq!(h[1].duration, None);
    }

    #[test]
    fn moroccan_30th_day_is_uncertain() {
        let h = parse_hijri(HIJRI);
        let d = resolve_hijri(Date::new(2026, 12, 11), &h[..]);
        // Day 30 of the first month (duration 30) is a normal date.
        assert_eq!(d.map(|x| (x.day, x.month, x.uncertain)), Some((30, 5, false)));
        let open = vec![HijriEntry { start: Date::new(2026, 12, 12), month: 6, year: 1448, duration: None }];
        let d30 = resolve_hijri(Date::new(2027, 1, 10), &open).unwrap();
        assert_eq!((d30.day, d30.uncertain), (30, true));
    }
}
