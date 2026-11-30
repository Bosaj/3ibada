//! AlAdhan monthly calendar client (parsing only; the HTTP call lives in the platform layer).
use crate::model::*;
use crate::time::{parse_hm, Date};
use serde_json::Value;

pub fn calendar_url(loc: &Location, y: i32, m: u8) -> String {
    format!(
        "https://api.aladhan.com/v1/calendar/{y}/{m}?latitude={:.4}&longitude={:.4}&method={}&school={}",
        loc.lat, loc.lon, loc.method.api_id(), if loc.asr_hanafi { 1 } else { 0 }
    )
}

fn num(v: &Value) -> Option<i64> { v.as_i64().or_else(|| v.as_str().and_then(|s| s.trim().parse().ok())) }

pub fn parse_calendar(json: &str) -> Vec<Day> {
    let Ok(root) = serde_json::from_str::<Value>(json) else { return vec![] };
    let Some(data) = root["data"].as_array() else { return vec![] };
    let mut out = Vec::with_capacity(data.len());
    for item in data {
        let g = &item["date"]["gregorian"];
        let h = &item["date"]["hijri"];
        let (Some(day), Some(month), Some(year)) = (num(&g["day"]), num(&g["month"]["number"]), num(&g["year"])) else { continue };
        let tm = |k: &str| item["timings"][k].as_str().and_then(parse_hm).unwrap_or(0);
        out.push(Day {
            date: Date::new(year as i32, month as u8, day as u8),
            t: [tm("Fajr"), tm("Sunrise"), tm("Dhuhr"), tm("Asr"), tm("Maghrib"), tm("Isha")],
            hijri: Hijri {
                day: num(&h["day"]).unwrap_or(1) as u8,
                month: num(&h["month"]["number"]).unwrap_or(1) as u8,
                year: num(&h["year"]).unwrap_or(1448) as i32,
                uncertain: false,
            },
            source: Source::AlAdhan,
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_response() {
        let j = r#"{"code":200,"data":[{"timings":{"Fajr":"06:12 (CET)","Sunrise":"07:40 (CET)","Dhuhr":"13:00 (CET)","Asr":"15:50 (CET)","Maghrib":"18:20 (CET)","Isha":"19:45 (CET)"},"date":{"gregorian":{"day":"01","month":{"number":12},"year":"2026"},"hijri":{"day":"20","month":{"number":6},"year":"1448"}}}]}"#;
        let d = parse_calendar(j);
        assert_eq!(d.len(), 1);
        assert_eq!(d[0].date, Date::new(2026, 12, 1));
        assert_eq!(d[0].t[0], 6 * 60 + 12);
        assert_eq!(d[0].hijri.month, 6);
    }
}
