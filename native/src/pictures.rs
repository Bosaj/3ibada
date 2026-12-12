//! Photographs of great mosques and Islamic architecture, from Wikimedia Commons under
//! open licences. They are downloaded on demand (about 300 KB each) and cached, so the
//! exe stays small; each is shown with its author and licence.
use crate::model::Lang;
use std::path::PathBuf;

pub struct Pic {
    pub id: &'static str,
    /// Commons file name.
    pub file: &'static str,
    pub en: &'static str,
    pub fr: &'static str,
    pub ar: &'static str,
    pub place: &'static str,
    pub author: &'static str,
    pub license: &'static str,
}

pub static PICS: &[Pic] = &[
    Pic { id: "kaaba", file: "The Kaaba during Hajj - edited.jpg", en: "The Kaaba, Masjid al-Haram", fr: "La Kaaba, Masjid al-Haram", ar: "الكعبة المشرفة، المسجد الحرام", place: "Makkah", author: "Adli Wahid, edited by Basile Morin", license: "CC BY-SA 4.0" },
    Pic { id: "nabawi", file: "Worshippers at the Prophet's Mosque in Medina (2022).jpg", en: "The Prophet's Mosque", fr: "La Mosquée du Prophète", ar: "المسجد النبوي الشريف", place: "Medina", author: "Unknown author", license: "CC BY-SA 4.0" },
    Pic { id: "aqsa", file: "Jerusalem-2013-Temple Mount-Dome of the Rock-Detail 01.jpg", en: "Dome of the Rock, al-Aqsa", fr: "Dôme du Rocher, al-Aqsa", ar: "قبة الصخرة، المسجد الأقصى", place: "Al-Quds", author: "Godot13", license: "CC BY-SA 4.0" },
    Pic { id: "hassan2", file: "Sunshine on mosque Hassan II in Casablanca, Morocco - Flickr - Milamber's portfolio.jpg", en: "Hassan II Mosque", fr: "Mosquée Hassan II", ar: "مسجد الحسن الثاني", place: "Casablanca", author: "Milamber's portfolio", license: "CC BY 2.0" },
    Pic { id: "koutoubia", file: "Kutubiyya Mosque, Marrakesh, Morocco, 20250124 1834 7027.jpg", en: "Koutoubia Mosque", fr: "Mosquée Koutoubia", ar: "جامع الكتبية", place: "Marrakesh", author: "Jakub Hałun", license: "CC BY 4.0" },
    Pic { id: "kairouan", file: "The Minaret of the Great Mosque Okba of Kairouan, Tunisia.jpg", en: "Great Mosque of Kairouan", fr: "Grande Mosquée de Kairouan", ar: "جامع عقبة بن نافع بالقيروان", place: "Kairouan", author: "Monaam Ben Fredj", license: "CC BY-SA 4.0" },
    Pic { id: "bluemosque", file: "Blue Mosque Courtyard Dusk Wikimedia Commons.jpg", en: "Sultan Ahmed Mosque", fr: "Mosquée Sultan Ahmed", ar: "جامع السلطان أحمد", place: "Istanbul", author: "Benh LIEU SONG", license: "CC BY-SA 3.0" },
    Pic { id: "zayed", file: "Sheikh Zayed Grand Mosque @ Abu Dhabi (15856602738).jpg", en: "Sheikh Zayed Grand Mosque", fr: "Grande Mosquée Cheikh Zayed", ar: "جامع الشيخ زايد الكبير", place: "Abu Dhabi", author: "Guilhem Vellut", license: "CC BY 2.0" },
    Pic { id: "badshahi", file: "Badshahi mosque of Lahore, Pakistan.jpg", en: "Badshahi Mosque", fr: "Mosquée Badshahi", ar: "المسجد البادشاهي", place: "Lahore", author: "Zapata1000", license: "CC BY-SA 4.0" },
    Pic { id: "alhambra", file: "Alhambra Löwenhof mit Löwenbrunnen 2014.jpg", en: "Court of the Lions, Alhambra", fr: "Cour des Lions, Alhambra", ar: "بهو السباع، قصر الحمراء", place: "Granada", author: "Tuxyso", license: "CC BY-SA 3.0" },
    Pic { id: "cordoba", file: "Mezquita-Catedral de Córdoba - Blending of Christian and Moorish architecture.jpg", en: "Great Mosque of Córdoba", fr: "Mosquée de Cordoue", ar: "جامع قرطبة", place: "Córdoba", author: "Martinvl", license: "CC BY-SA 4.0" },
];

pub fn name(p: &Pic, lang: Lang) -> &'static str {
    match lang { Lang::Ar => p.ar, Lang::Fr => p.fr, _ => p.en }
}

pub fn credit(p: &Pic) -> String { format!("Photo: {} · {} · Wikimedia Commons", p.author, p.license) }

pub fn path(p: &Pic) -> PathBuf { crate::settings::data_dir().join("pictures").join(format!("{}.jpg", p.id)) }

pub fn ready(p: &Pic) -> bool { path(p).exists() }

/// `none`, `daily` or a picture id. Daily rotates through the list, one per day.
pub fn chosen(sel: &str, day: i64) -> Option<&'static Pic> {
    match sel {
        "none" | "" => None,
        "daily" => Some(&PICS[(day.rem_euclid(PICS.len() as i64)) as usize]),
        id => PICS.iter().find(|p| p.id == id),
    }
}

fn encode(s: &str) -> String {
    s.bytes().map(|b| match b {
        b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'(' | b')' | b',' => (b as char).to_string(),
        b' ' => "_".into(),
        _ => format!("%{:02X}", b),
    }).collect()
}

/// Commons serves a 1600 px wide JPEG through Special:FilePath (WinHTTP follows the redirect).
pub fn url(p: &Pic) -> String { format!("https://commons.wikimedia.org/wiki/Special:FilePath/{}?width=1600", encode(p.file)) }

/// Blocking download; keeps the file only if it is a real JPEG.
pub fn download(p: &Pic) -> bool {
    if ready(p) { return true; }
    let Some(bytes) = crate::win::http_bytes(&url(p)) else { return false };
    if !bytes.starts_with(&[0xFF, 0xD8]) { return false; }
    let dir = crate::settings::data_dir().join("pictures");
    let _ = std::fs::create_dir_all(&dir);
    std::fs::write(path(p), bytes).is_ok()
}
