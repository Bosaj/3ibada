//! Domain types shared by the schedule engine and the UI.
use crate::time::Date;
use serde::{Deserialize, Serialize};

pub const PRAYERS: usize = 6;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Prayer {
    Fajr = 0,
    Chorouq = 1,
    Dhuhr = 2,
    Asr = 3,
    Maghrib = 4,
    Isha = 5,
}

impl Prayer {
    pub const ALL: [Prayer; PRAYERS] = [Prayer::Fajr, Prayer::Chorouq, Prayer::Dhuhr, Prayer::Asr, Prayer::Maghrib, Prayer::Isha];
    /// The five obligatory prayers (Chorouq is a marker, not a prayer).
    pub const OBLIGATORY: [Prayer; 5] = [Prayer::Fajr, Prayer::Dhuhr, Prayer::Asr, Prayer::Maghrib, Prayer::Isha];
    pub fn idx(self) -> usize { self as usize }
}

/// The four Sunni schools. Maliki, Shafi'i and Hanbali start Asr when a shadow equals the
/// object's length; Hanafi waits until it is twice as long.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Madhab { Maliki, Shafii, Hanbali, Hanafi }

impl Madhab {
    pub const ALL: [Madhab; 4] = [Madhab::Maliki, Madhab::Shafii, Madhab::Hanbali, Madhab::Hanafi];
    pub fn hanafi_asr(self) -> bool { self == Madhab::Hanafi }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Method {
    Karachi, Isna, MuslimWorldLeague, UmmAlQura, Egyptian, GulfRegion, Kuwait, Qatar,
    SingaporeMuis, UoifFrance, DiyanetTurkey, MoonsightingCommittee, Dubai, MoroccoHabous,
}

impl Method {
    pub const ALL: [Method; 14] = [
        Method::MoroccoHabous, Method::MuslimWorldLeague, Method::Isna, Method::UmmAlQura, Method::Egyptian,
        Method::Karachi, Method::GulfRegion, Method::Kuwait, Method::Qatar, Method::SingaporeMuis,
        Method::UoifFrance, Method::DiyanetTurkey, Method::MoonsightingCommittee, Method::Dubai,
    ];

    /// AlAdhan API method id.
    pub fn api_id(self) -> u32 {
        match self {
            Method::Karachi => 1, Method::Isna => 2, Method::MuslimWorldLeague => 3, Method::UmmAlQura => 4,
            Method::Egyptian => 5, Method::GulfRegion => 8, Method::Kuwait => 9, Method::Qatar => 10,
            Method::SingaporeMuis => 11, Method::UoifFrance => 12, Method::DiyanetTurkey => 13,
            Method::MoonsightingCommittee => 15, Method::Dubai => 16, Method::MoroccoHabous => 21,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Method::MoroccoHabous => "Morocco (Habous)",
            Method::MuslimWorldLeague => "Muslim World League",
            Method::Isna => "ISNA (North America)",
            Method::UmmAlQura => "Umm Al-Qura (Makkah)",
            Method::Egyptian => "Egyptian Authority",
            Method::Karachi => "Karachi (UISK)",
            Method::GulfRegion => "Gulf Region",
            Method::Kuwait => "Kuwait",
            Method::Qatar => "Qatar",
            Method::SingaporeMuis => "Singapore (MUIS)",
            Method::UoifFrance => "France (UOIF)",
            Method::DiyanetTurkey => "Turkey (Diyanet)",
            Method::MoonsightingCommittee => "Moonsighting Committee",
            Method::Dubai => "Dubai",
        }
    }

    pub fn for_country(code: &str, name: &str) -> Method {
        let cc = code.trim().to_uppercase();
        let n = name.trim().to_lowercase();
        if cc == "MA" || n.contains("morocco") || n.contains("maroc") {
            return Method::MoroccoHabous;
        }
        match cc.as_str() {
            "US" | "CA" => Method::Isna,
            "SA" => Method::UmmAlQura,
            "FR" => Method::UoifFrance,
            "TR" => Method::DiyanetTurkey,
            "EG" => Method::Egyptian,
            "AE" => Method::Dubai,
            "QA" => Method::Qatar,
            "KW" => Method::Kuwait,
            "PK" | "IN" | "BD" => Method::Karachi,
            "SG" | "MY" | "ID" => Method::SingaporeMuis,
            "GB" => Method::MoonsightingCommittee,
            _ => Method::MuslimWorldLeague,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Source { Habous, AlAdhan, Offline }

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Hijri {
    pub day: u8,
    pub month: u8,
    pub year: i32,
    /// Moroccan 30th day depends on moon sighting, so it is not final.
    pub uncertain: bool,
}

pub const HIJRI_AR: [&str; 12] = ["محرم", "صفر", "ربيع الأول", "ربيع الآخر", "جمادى الأولى", "جمادى الآخرة", "رجب", "شعبان", "رمضان", "شوال", "ذو القعدة", "ذو الحجة"];
pub const HIJRI_LATN: [&str; 12] = ["Muharram", "Safar", "Rabi' al-Awwal", "Rabi' al-Akhir", "Jumada al-Ula", "Jumada al-Akhira", "Rajab", "Sha'ban", "Ramadan", "Shawwal", "Dhu al-Qi'dah", "Dhu al-Hijjah"];

impl Hijri {
    pub fn month_name(&self, lang: Lang) -> &'static str {
        let i = (self.month.clamp(1, 12) - 1) as usize;
        if lang == Lang::Ar { HIJRI_AR[i] } else { HIJRI_LATN[i] }
    }

    pub fn format(&self, lang: Lang) -> String {
        if self.uncertain {
            return match lang {
                Lang::Ar => format!("29/30 {} {}", self.month_name(lang), self.year),
                _ => format!("29/30 {} {} AH", self.month_name(lang), self.year),
            };
        }
        match lang {
            Lang::Ar => format!("{} {} {}هـ", self.day, self.month_name(lang), self.year),
            _ => format!("{} {} {} AH", self.day, self.month_name(lang), self.year),
        }
    }
}

/// One day of prayer times, stored as minutes after local midnight.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Day {
    pub date: Date,
    pub t: [u16; PRAYERS],
    pub hijri: Hijri,
    pub source: Source,
}

impl Day {
    pub fn time(&self, p: Prayer) -> u16 { self.t[p.idx()] }

    pub fn with_offsets(mut self, o: &[i16; PRAYERS]) -> Day {
        for i in 0..PRAYERS {
            self.t[i] = ((self.t[i] as i32 + o[i] as i32).rem_euclid(1440)) as u16;
        }
        self
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Lang { En, Fr, Ar, Es, De, Nl, Tr, Id }

impl Lang {
    pub fn is_rtl(self) -> bool { self == Lang::Ar }
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Location {
    pub morocco: bool,
    pub code: u32,
    pub name: String,
    pub name_ar: String,
    pub country: String,
    pub lat: f64,
    pub lon: f64,
    pub utc_min: Option<i32>,
    pub method: Method,
    pub asr_hanafi: bool,
    pub offsets: [i16; PRAYERS],
}

impl Default for Location {
    fn default() -> Self {
        Location {
            morocco: true, code: 58, name: "Casablanca".into(), name_ar: "الدار البيضاء".into(),
            country: "Morocco".into(), lat: 33.5731, lon: -7.5898, utc_min: None,
            method: Method::MoroccoHabous, asr_hanafi: false, offsets: [0; PRAYERS],
        }
    }
}

impl Location {
    pub fn display(&self, lang: Lang) -> &str {
        if lang == Lang::Ar && !self.name_ar.is_empty() { &self.name_ar } else { &self.name }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Theme { Light, Dark, System }

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Sound {
    Chime, Melodic, Custom, Silent, AdhanCasablanca, AdhanFakhri, AdhanCalm, Quran,
    AdhanMecca, AdhanMedina, AdhanShalkar, AdhanHistoric, AdhanAzeez, AdhanAndrewler,
    /// Fajr only: it has "as-salatu khayrun min an-nawm".
    AdhanFajrMalmo,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum LockPlace { Right, Left }

/// Where the taskbar pill sits. Auto finds free room on the bar, nearest the clock.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum PillPlace { Auto, Clock, Start }

/// What the taskbar pill shows: bits of `Settings::pill_show`.
pub mod pill_part {
    pub const LOGO: u8 = 1;
    pub const NAME: u8 = 2;
    pub const TIME: u8 = 4;
    pub const COUNTDOWN: u8 = 8;
    pub const HIJRI: u8 = 16;
    pub const BAR: u8 = 32;
    pub const DEFAULT: u8 = LOGO | NAME | TIME | COUNTDOWN | BAR;
}

/// What the desktop widget shows: bits of `Settings::widget_show`.
pub mod widget_part {
    pub const DATE: u8 = 1;
    pub const HIJRI: u8 = 2;
    pub const NEXT: u8 = 4;
    pub const TIMES: u8 = 8;
    pub const SUNRISE: u8 = 16;
    pub const COUNTDOWN: u8 = 32;
    pub const DEFAULT: u8 = DATE | HIJRI | TIMES | SUNRISE | COUNTDOWN;
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum WidgetSize { Small, Medium, Large }

impl WidgetSize {
    pub fn scale(self) -> f32 { match self { WidgetSize::Small => 0.85, WidgetSize::Medium => 1.0, WidgetSize::Large => 1.25 } }
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub location: Location,
    pub lang: Lang,
    pub theme: Theme,
    pub hour24: bool,
    pub pill_enabled: bool,
    pub pill_offset: i32,
    pub pill_place: PillPlace,
    pub pill_show: u8,
    pub widget_enabled: bool,
    pub widget_x: Option<i32>,
    pub widget_y: Option<i32>,
    pub widget_opacity: u8,
    pub widget_locked: bool,
    pub widget_show: u8,
    pub widget_size: WidgetSize,
    pub autostart: bool,
    pub sound: Sound,
    /// A different sound for the Fajr adhan; None plays `sound` as for the other prayers.
    pub fajr_sound: Option<Sound>,
    /// The user's school for Asr. None (older settings) follows `location.asr_hanafi`.
    pub madhab: Option<Madhab>,
    /// The one-time offer to add Start menu and desktop shortcuts was answered.
    pub shortcut_offer_done: bool,
    pub custom_sound: Option<String>,
    pub reminder_min: u32,
    pub alerts: [bool; PRAYERS],
    pub lock_enabled: bool,
    pub lock_place: LockPlace,
    pub ramadan_mode: bool,
    pub imsak_min: u8,
    pub suhoor_min: u8,
    pub friday_reminders: bool,
    pub adhkar_reminders: bool,
    pub event_reminders: bool,
    pub hotkey: bool,
    /// Font family for Arabic; empty = Bouazzi Maghribi.
    pub arabic_font: String,
    /// Font family for Latin prayer names; empty = Sitka Banner.
    pub latin_font: String,
    /// Font files the user loaded (.ttf / .otf).
    pub font_files: Vec<String>,
    /// "none", "daily" or a picture id.
    pub picture: String,
    pub picture_on_lock: bool,
}

impl Settings {
    /// The sound for a prayer's adhan: Fajr may have its own.
    pub fn adhan_sound(&self, fajr: bool) -> Sound {
        if fajr { self.fajr_sound.unwrap_or(self.sound) } else { self.sound }
    }

    /// The chosen school, for display. Older settings only stored "Hanafi or not".
    pub fn madhab(&self) -> Madhab {
        self.madhab.unwrap_or(if self.location.asr_hanafi { Madhab::Hanafi } else { Madhab::Maliki })
    }

    pub fn set_madhab(&mut self, m: Madhab) {
        self.madhab = Some(m);
        self.location.asr_hanafi = m.hanafi_asr();
    }
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            location: Location::default(), lang: Lang::En, theme: Theme::System, hour24: true,
            pill_enabled: true, pill_offset: 8, pill_place: PillPlace::Auto, pill_show: pill_part::DEFAULT,
            widget_enabled: false, widget_x: None, widget_y: None,
            widget_opacity: 96, widget_locked: false, widget_show: widget_part::DEFAULT, widget_size: WidgetSize::Medium, autostart: false, sound: Sound::Melodic, fajr_sound: None, madhab: None, shortcut_offer_done: false,
            custom_sound: None, reminder_min: 15, alerts: [true, false, true, true, true, true],
            lock_enabled: false, lock_place: LockPlace::Right,
            ramadan_mode: true, imsak_min: 10, suhoor_min: 45, friday_reminders: true,
            adhkar_reminders: false, event_reminders: true, hotkey: true,
            arabic_font: String::new(), latin_font: String::new(), font_files: Vec::new(),
            picture: "daily".into(), picture_on_lock: false,
        }
    }
}
