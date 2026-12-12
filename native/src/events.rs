//! Islamic calendar events and the extra reminders: Ramadan (suhoor, imsak, iftar),
//! Friday (Surat al-Kahf, Jumu'a), morning/evening adhkar, and the eve of each event.
//! Pure functions: the shell asks "what fires at this minute?" and shows the result.
use crate::hijri;
use crate::i18n::{self, K};
use crate::model::*;
use crate::time::fmt_hm;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ev { NewYear, Ashura, Mawlid, IsraMiraj, MidShaban, RamadanStart, LaylatQadr, EidFitr, Arafah, EidAdha, WhiteDay }

/// The event that falls on a Hijri date, if any.
pub fn on(h: &Hijri) -> Option<Ev> {
    match (h.month, h.day) {
        (1, 1) => Some(Ev::NewYear),
        (1, 10) => Some(Ev::Ashura),
        (3, 12) => Some(Ev::Mawlid),
        (7, 27) => Some(Ev::IsraMiraj),
        (8, 15) => Some(Ev::MidShaban),
        (9, 1) => Some(Ev::RamadanStart),
        (9, 27) => Some(Ev::LaylatQadr),
        (10, 1) => Some(Ev::EidFitr),
        (12, 9) => Some(Ev::Arafah),
        (12, 10) => Some(Ev::EidAdha),
        // The white days: no fasting on 13 Dhu al-Hijjah (days of Tashriq).
        (12, 13) => None,
        (_, 13..=15) if h.month != 9 => Some(Ev::WhiteDay),
        _ => None,
    }
}

pub fn name(lang: Lang, e: Ev) -> &'static str {
    use Ev::*;
    use Lang::*;
    if let Some(s) = crate::i18n_extra::event(lang, e) { return s; }
    let lang = if matches!(lang, Ar | Fr) { lang } else { En };
    match (e, lang) {
        (NewYear, Ar) => "رأس السنة الهجرية", (NewYear, Fr) => "Nouvel an hégirien", (NewYear, En) => "Islamic New Year",
        (Ashura, Ar) => "عاشوراء", (Ashura, _) => "Ashura",
        (Mawlid, Ar) => "المولد النبوي", (Mawlid, Fr) => "Mawlid (naissance du Prophète)", (Mawlid, En) => "Mawlid an-Nabi",
        (IsraMiraj, Ar) => "الإسراء والمعراج", (IsraMiraj, Fr) => "Isra et Mi'raj", (IsraMiraj, En) => "Isra and Mi'raj",
        (MidShaban, Ar) => "ليلة النصف من شعبان", (MidShaban, Fr) => "Mi-Cha'bane", (MidShaban, En) => "Mid-Sha'ban",
        (RamadanStart, Ar) => "أول رمضان", (RamadanStart, Fr) => "Début du Ramadan", (RamadanStart, En) => "First of Ramadan",
        (LaylatQadr, Ar) => "ليلة القدر (27)", (LaylatQadr, Fr) => "Laylat al-Qadr (27)", (LaylatQadr, En) => "Laylat al-Qadr (27th)",
        (EidFitr, Ar) => "عيد الفطر", (EidFitr, Fr) => "Aïd al-Fitr", (EidFitr, En) => "Eid al-Fitr",
        (Arafah, Ar) => "يوم عرفة", (Arafah, Fr) => "Jour d'Arafat", (Arafah, En) => "Day of Arafah",
        (EidAdha, Ar) => "عيد الأضحى", (EidAdha, Fr) => "Aïd al-Adha", (EidAdha, En) => "Eid al-Adha",
        (WhiteDay, Ar) => "الأيام البيض", (WhiteDay, Fr) => "Jours blancs (jeûne)", (WhiteDay, En) => "White Days (fast)",
        // Only En, Fr and Ar reach this match (see above).
        (_, _) => name(En, e),
    }
}

/// Hijri date of `date`, aligned to the official date of `today` (moon sighting can
/// differ from the arithmetic calendar by a day or two).
pub fn hijri_of(today: &Day, date: crate::time::Date) -> Hijri {
    let mut adj = 0;
    for a in [0i64, -1, 1, -2, 2] {
        let h = hijri::from_gregorian(today.date, a);
        if h.day == today.hijri.day && h.month == today.hijri.month { adj = a; break; }
    }
    hijri::from_gregorian(date, adj)
}

/// Next major event (white days left out), with the number of days until it.
pub fn next_event(today: &Day) -> Option<(Ev, i64)> {
    (0..=400).find_map(|n| {
        let h = if n == 0 { today.hijri } else { hijri_of(today, today.date.add(n)) };
        on(&h).filter(|e| *e != Ev::WhiteDay).map(|e| (e, n))
    })
}

pub fn ramadan_day(today: &Day) -> Option<u8> { (today.hijri.month == 9).then_some(today.hijri.day) }

pub fn imsak(today: &Day, s: &Settings) -> u16 { (today.time(Prayer::Fajr) as i32 - s.imsak_min as i32).rem_euclid(1440) as u16 }

#[derive(Clone, Debug, PartialEq)]
pub struct Alert {
    /// Identifies the alert for de-duplication within a minute.
    pub key: (u8, u8),
    pub title: String,
    pub minute: u16,
    pub sub: String,
    pub sound: bool,
}

/// Everything that fires at minute `m` (minutes after midnight) on `today`.
pub fn alerts_at(today: &Day, tomorrow: &Day, m: u16, s: &Settings) -> Vec<Alert> {
    let l = s.lang;
    let city = s.location.display(l).to_string();
    let hm = |t: u16| fmt_hm(t, s.hour24);
    let ramadan = s.ramadan_mode && today.hijri.month == 9;
    let friday = today.date.weekday() == 4;
    let mut out = Vec::new();
    let mut push = |kind: u8, idx: u8, title: String, minute: u16, sub: String, sound: bool| {
        out.push(Alert { key: (kind, idx), title, minute, sub: format!("{sub} · {city}"), sound });
    };

    for p in Prayer::ALL {
        let t = today.time(p);
        let on = s.alerts[p.idx()];
        let name = i18n::prayer(l, p);
        if on && t == m {
            if ramadan && p == Prayer::Maghrib {
                push(0, p.idx() as u8, i18n::t(l, K::Iftar).to_string(), t, format!("{} {}", i18n::t(l, K::TimeFor), name), true);
            } else {
                push(0, p.idx() as u8, name.to_string(), t, format!("{} {}", i18n::t(l, K::TimeFor), name), true);
            }
        }
        // Regular reminder; on Friday the Dhuhr reminder becomes the Jumu'a reminder.
        let r = s.reminder_min as i32;
        let jumua = friday && s.friday_reminders && p == Prayer::Dhuhr;
        if on && r > 0 && p != Prayer::Chorouq && !jumua && t as i32 - r == m as i32 {
            push(1, p.idx() as u8, name.to_string(), t, format!("{} {} {} {}", name, i18n::t(l, K::In), r, i18n::t(l, K::MinShort)), false);
        }
    }

    if ramadan {
        let fajr = today.time(Prayer::Fajr);
        let imsak = imsak(today, s);
        if s.suhoor_min > 0 && (fajr as i32 - s.suhoor_min as i32).rem_euclid(1440) as u16 == m {
            push(2, 0, i18n::t(l, K::Suhoor).to_string(), imsak, format!("{} {}", i18n::t(l, K::Imsak), hm(imsak)), false);
        }
        if s.imsak_min > 0 && imsak == m {
            push(3, 0, i18n::t(l, K::Imsak).to_string(), imsak, format!("{} {}", i18n::prayer(l, Prayer::Fajr), hm(fajr)), false);
        }
    }

    if friday && s.friday_reminders {
        if m == 9 * 60 {
            push(4, 0, i18n::t(l, K::Kahf).to_string(), m, i18n::t(l, K::KahfSub).to_string(), false);
        }
        let dhuhr = today.time(Prayer::Dhuhr);
        if dhuhr as i32 - 45 == m as i32 {
            push(5, 0, i18n::t(l, K::Jumua).to_string(), dhuhr, i18n::t(l, K::JumuaSub).to_string(), false);
        }
    }

    if s.adhkar_reminders {
        if today.time(Prayer::Fajr) + 20 == m {
            push(6, 0, i18n::t(l, K::MorningAdhkar).to_string(), m, i18n::t(l, K::AdhkarSub).to_string(), false);
        }
        if today.time(Prayer::Asr) + 20 == m {
            push(7, 0, i18n::t(l, K::EveningAdhkar).to_string(), m, i18n::t(l, K::AdhkarSub).to_string(), false);
        }
    }

    // The Islamic day begins at Maghrib: announce tomorrow's event then.
    if s.event_reminders && today.time(Prayer::Maghrib) == m {
        if let Some(e) = on(&tomorrow.hijri) {
            push(8, 0, name(l, e).to_string(), m, format!("{} · {}", i18n::t(l, K::Tomorrow), tomorrow.hijri.format(l)), false);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::time::Date;

    fn day(date: Date, hm: u8, hd: u8) -> Day {
        Day { date, t: [300, 400, 760, 930, 1050, 1140], hijri: Hijri { day: hd, month: hm, year: 1448, uncertain: false }, source: Source::Offline }
    }

    #[test]
    fn events_on_dates() {
        let h = |m, d| Hijri { day: d, month: m, year: 1448, uncertain: false };
        assert_eq!(on(&h(10, 1)), Some(Ev::EidFitr));
        assert_eq!(on(&h(12, 10)), Some(Ev::EidAdha));
        assert_eq!(on(&h(5, 14)), Some(Ev::WhiteDay));
        assert_eq!(on(&h(9, 14)), None); // Ramadan is fasting anyway
        assert_eq!(on(&h(12, 13)), None); // Tashriq
        assert_eq!(on(&h(4, 2)), None);
    }

    #[test]
    fn ramadan_alerts() {
        let s = Settings::default();
        let d = day(Date::new(2027, 2, 10), 9, 2); // a Wednesday
        let next = day(Date::new(2027, 2, 11), 9, 3);
        let at = |m| alerts_at(&d, &next, m, &s);
        assert!(at(300 - 45).iter().any(|a| a.key == (2, 0)), "suhoor");
        assert!(at(300 - 10).iter().any(|a| a.key == (3, 0)), "imsak");
        let iftar = at(1050);
        assert!(iftar.iter().any(|a| a.key == (0, 4) && a.title == "Iftar" && a.sound));
    }

    #[test]
    fn friday_and_eve() {
        let s = Settings::default();
        let fri = day(Date::new(2026, 12, 18), 6, 27); // Friday
        let sat = day(Date::new(2026, 12, 19), 6, 28);
        assert!(alerts_at(&fri, &sat, 540, &s).iter().any(|a| a.key == (4, 0)), "kahf");
        assert!(alerts_at(&fri, &sat, 760 - 45, &s).iter().any(|a| a.key == (5, 0)), "jumua");
        // The normal 15-minute Dhuhr reminder is replaced on Friday.
        assert!(!alerts_at(&fri, &sat, 760 - 15, &s).iter().any(|a| a.key == (1, 2)));
        let eve = day(Date::new(2027, 3, 9), 9, 29);
        let eid = day(Date::new(2027, 3, 10), 10, 1);
        assert!(alerts_at(&eve, &eid, 1050, &s).iter().any(|a| a.key == (8, 0) && a.title == "Eid al-Fitr"));
    }

    #[test]
    fn next_event_is_found() {
        let d = day(Date::new(2026, 12, 12), 7, 2); // 2 Rajab 1448
        let (e, n) = next_event(&d).unwrap();
        assert_eq!(e, Ev::IsraMiraj);
        assert_eq!(n, 25);
    }
}
