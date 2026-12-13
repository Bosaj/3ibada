//! The Forty Hadith of an-Nawawi, compiled into the exe: Arabic, with English, French
//! and Turkish translations. Text from fawazahmed0/hadith-api (public domain, The
//! Unlicense); see res/hadith/SOURCE.txt.
use crate::model::Lang;
use std::sync::OnceLock;

static RAW: &str = include_str!("../res/hadith/nawawi.json");

#[derive(serde::Deserialize, Default)]
struct Data { ar: Vec<String>, en: Vec<String>, fr: Vec<String>, tr: Vec<String> }

fn data() -> &'static Data {
    static D: OnceLock<Data> = OnceLock::new();
    D.get_or_init(|| serde_json::from_str(RAW).unwrap_or_default())
}

pub fn count() -> usize { data().ar.len() }

pub fn arabic(i: usize) -> &'static str { data().ar.get(i).map(String::as_str).unwrap_or("") }

/// The translation shown next to the Arabic, and whether it is the English fallback
/// (Spanish, German, Dutch and Indonesian have no translation in the collection).
/// None in the Arabic interface.
pub fn translation(i: usize, lang: Lang) -> Option<(&'static str, bool)> {
    let d = data();
    let (list, fallback) = match lang {
        Lang::Ar => return None,
        Lang::Fr => (&d.fr, false),
        Lang::Tr => (&d.tr, false),
        Lang::En => (&d.en, false),
        _ => (&d.en, true),
    };
    list.get(i).map(|s| (s.as_str(), fallback))
}

/// The hadith of the day: the collection in order, one a day, round and round.
pub fn of_day(day: i64) -> usize { if count() == 0 { 0 } else { day.rem_euclid(count() as i64) as usize } }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_forty_two_in_every_language() {
        assert_eq!(count(), 42);
        for i in 0..count() {
            assert!(!arabic(i).is_empty());
            for l in [Lang::En, Lang::Fr, Lang::Tr, Lang::Es] { assert!(!translation(i, l).unwrap().0.is_empty()); }
            assert!(!arabic(i).contains('<'), "html left in hadith {}", i + 1);
        }
        assert!(translation(0, Lang::Ar).is_none());
        assert!(translation(0, Lang::De).unwrap().1);
        assert!(!translation(0, Lang::Fr).unwrap().1);
    }

    #[test]
    fn day_wraps() {
        assert_eq!(of_day(0), 0);
        assert_eq!(of_day(42), 0);
        assert_eq!(of_day(-1), 41);
    }
}
