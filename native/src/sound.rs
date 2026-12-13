//! Adhan sound: a synthesised Hijaz-flavoured chime (no audio assets in the binary),
//! a recorded adhan or Qur'an recitation downloaded once and cached, or a user file.
//! WAV plays through PlaySound, MP3 and others through MCI.
use crate::model::Sound;
use crate::win::wide;
use std::f64::consts::PI;
use std::sync::OnceLock;
use windows::core::{w, PCWSTR};
use windows::Win32::Media::Audio::*;
use windows::Win32::Media::Multimedia::mciSendStringW;

/// A recording fetched on first use. All are free to redistribute. Audio taken from
/// Commons videos is kept, with credits, in the repository's sounds/ folder.
pub struct Track { pub sound: Sound, pub id: &'static str, pub url: &'static str, pub credit: &'static str, pub mb: f32 }

pub const TRACKS: [Track; 11] = [
    Track { sound: Sound::AdhanCasablanca, id: "adhan-hassan2", mb: 2.9,
        url: "https://upload.wikimedia.org/wikipedia/commons/transcoded/9/9c/Llamada_a_oraci%C3%B3n_Mezquita_Hassan_II.wav/Llamada_a_oraci%C3%B3n_Mezquita_Hassan_II.wav.mp3",
        credit: "Fraguando · CC BY-SA 4.0 · Wikimedia Commons" },
    // Louder copy of the Commons file (it was about 10 dB quieter than the rest); a new id
    // makes copies of the old, quiet file download again.
    Track { sound: Sound::AdhanFakhri, id: "adhan-fakhri-2", mb: 1.9,
        url: "https://raw.githubusercontent.com/Bosaj/3ibada/main/sounds/adhan-fakhri.mp3",
        credit: "Public domain · Wikimedia Commons" },
    Track { sound: Sound::AdhanCalm, id: "adhan-calm", mb: 1.8,
        url: "https://upload.wikimedia.org/wikipedia/commons/transcoded/b/b0/Beautiful_adhan.ogg/Beautiful_adhan.ogg.mp3",
        credit: "Adam-synagda · CC0 · Wikimedia Commons" },
    Track { sound: Sound::AdhanMecca, id: "adhan-mecca", mb: 2.3,
        url: "https://raw.githubusercontent.com/Bosaj/3ibada/main/sounds/adhan-mecca.mp3",
        credit: "Seyfula Islam · CC BY 3.0 · Wikimedia Commons" },
    Track { sound: Sound::AdhanMedina, id: "adhan-medina", mb: 4.8,
        url: "https://upload.wikimedia.org/wikipedia/commons/transcoded/7/7c/33937_ejaz215_call-to-prayer-from-the-prophet-s-mo.ogg/33937_ejaz215_call-to-prayer-from-the-prophet-s-mo.ogg.mp3",
        credit: "ejaz215 · CC BY 3.0 · Freesound, Wikimedia Commons" },
    Track { sound: Sound::AdhanShalkar, id: "adhan-shalkar", mb: 1.7,
        url: "https://raw.githubusercontent.com/Bosaj/3ibada/main/sounds/adhan-shalkar.mp3",
        credit: "Esetok · CC BY-SA 4.0 · Wikimedia Commons" },
    Track { sound: Sound::AdhanHistoric, id: "adhan-hijaz-1800s", mb: 1.3,
        url: "https://upload.wikimedia.org/wikipedia/commons/transcoded/4/41/Oldest_recording_of_the_Quran_1885.oga/Oldest_recording_of_the_Quran_1885.oga.mp3",
        credit: "Snouck Hurgronje collection · Public domain · Wikimedia Commons" },
    Track { sound: Sound::AdhanAzeez, id: "adhan-azeez", mb: 1.4,
        url: "https://upload.wikimedia.org/wikipedia/commons/7/7d/The_Adhan_-_Muslim_Call_to_Prayer_-_Aaqib_Azeez.mp3",
        credit: "Atcovi · CC0 · Wikimedia Commons" },
    Track { sound: Sound::AdhanAndrewler, id: "adhan-andrewler", mb: 2.1,
        url: "https://upload.wikimedia.org/wikipedia/commons/transcoded/8/86/Azan.ogg/Azan.ogg.mp3",
        credit: "Andrewler · CC BY-SA 4.0 · Wikimedia Commons" },
    Track { sound: Sound::AdhanFajrMalmo, id: "adhan-fajr-malmo", mb: 2.9,
        url: "https://raw.githubusercontent.com/Bosaj/3ibada/main/sounds/adhan-fajr-malmo.mp3",
        credit: "Islamic Center Malmö · CC BY 3.0 · Wikimedia Commons" },
    Track { sound: Sound::Quran, id: "quran-fatiha-alafasy", mb: 0.8,
        url: "https://server8.mp3quran.net/afs/001.mp3",
        credit: "mp3quran.net" },
];

pub fn track(s: Sound) -> Option<&'static Track> { TRACKS.iter().find(|t| t.sound == s) }

pub fn path(t: &Track) -> std::path::PathBuf { crate::settings::data_dir().join("sounds").join(format!("{}.mp3", t.id)) }

/// True when the sound can play now: built in, or its recording is on disk.
pub fn ready(s: Sound) -> bool { track(s).map(|t| path(t).exists()).unwrap_or(true) }

/// Delete recordings no track uses any more (an older, replaced file) and unfinished
/// downloads. Only touches the app's own sounds folder.
pub fn prune() {
    let Ok(dir) = std::fs::read_dir(crate::settings::data_dir().join("sounds")) else { return };
    for e in dir.flatten() {
        let p = e.path();
        let stem = p.file_stem().and_then(|s| s.to_str()).unwrap_or("");
        let ext = p.extension().and_then(|s| s.to_str()).unwrap_or("");
        let known = ext == "mp3" && TRACKS.iter().any(|t| t.id == stem);
        if !known && (ext == "mp3" || ext == "part") { let _ = std::fs::remove_file(&p); }
    }
}

/// Fetch a recording. Blocking; call from a worker thread.
pub fn download(t: &Track) -> bool {
    let Some(bytes) = crate::win::http_bytes(t.url) else { return false };
    // An MP3 starts with an ID3 tag or an MPEG frame sync; anything else is an error page.
    let mp3 = bytes.starts_with(b"ID3") || (bytes.len() > 1 && bytes[0] == 0xFF && bytes[1] & 0xE0 == 0xE0);
    if bytes.len() < 100_000 || !mp3 { return false; }
    let p = path(t);
    if let Some(dir) = p.parent() { let _ = std::fs::create_dir_all(dir); }
    let tmp = p.with_extension("part");
    std::fs::write(&tmp, &bytes).is_ok() && std::fs::rename(&tmp, &p).is_ok()
}

/// True while a recording (or a long user file) is still playing.
pub fn playing() -> bool {
    let mut buf = [0u16; 32];
    let r = unsafe { mciSendStringW(w!("status adhan mode"), Some(&mut buf), None) };
    if r != 0 { return false; }
    let n = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..n]) == "playing"
}

fn play_file(path: &str) {
    stop();
    let lower = path.to_lowercase();
    if lower.ends_with(".wav") {
        let p = wide(path);
        unsafe { let _ = PlaySoundW(PCWSTR(p.as_ptr()), None, SND_FILENAME | SND_ASYNC | SND_NODEFAULT); }
    } else {
        let kind = if lower.ends_with(".mp3") { " type mpegvideo" } else { "" };
        let open = wide(&format!("open \"{path}\"{kind} alias adhan"));
        unsafe {
            let _ = mciSendStringW(PCWSTR(open.as_ptr()), None, None);
            let _ = mciSendStringW(w!("play adhan"), None, None);
        }
    }
}

static CHIME: OnceLock<Vec<u8>> = OnceLock::new();
static MELODIC: OnceLock<Vec<u8>> = OnceLock::new();

fn synth(melodic: bool) -> Vec<u8> {
    const RATE: u32 = 44_100;
    let notes: &[(f64, f64)] = if melodic {
        &[(293.66, 0.55), (311.13, 0.45), (369.99, 0.65), (392.00, 0.85), (440.00, 1.35)] // D Eb F# G A
    } else {
        &[(440.00, 0.45), (554.37, 0.95)]
    };
    let total_s: f64 = notes.iter().map(|n| n.1).sum::<f64>() + 0.35;
    let total = (RATE as f64 * total_s) as usize;
    let mut buf = vec![0i32; total];
    let mut cursor = 0usize;
    for &(freq, dur) in notes {
        let note_len = (RATE as f64 * dur) as usize;
        let render = (total - cursor).min((RATE as f64 * (dur + 0.30)) as usize);
        for i in 0..render {
            let t = i as f64 / RATE as f64;
            let env = (t / 0.018).min(1.0) * (-2.6 * t / dur).exp();
            let wave = 0.68 * (2.0 * PI * freq * t).sin() + 0.22 * (2.0 * PI * freq * 2.0 * t).sin() + 0.10 * (2.0 * PI * freq * 1.498 * t).sin();
            buf[cursor + i] += (wave * env * 11_500.0) as i32;
        }
        cursor += note_len;
    }
    let data_len = (total * 2) as u32;
    let mut out = Vec::with_capacity(44 + total * 2);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_len).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&RATE.to_le_bytes());
    out.extend_from_slice(&(RATE * 2).to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    for s in buf { out.extend_from_slice(&(s.clamp(-32768, 32767) as i16).to_le_bytes()); }
    out
}

pub fn stop() {
    unsafe {
        let _ = PlaySoundW(PCWSTR::null(), None, SND_PURGE);
        let _ = mciSendStringW(w!("close adhan"), None, None);
    }
}

pub fn play(mode: Sound, custom: Option<&str>) {
    match mode {
        Sound::Silent => {}
        Sound::Custom => {
            if let Some(path) = custom.filter(|p| std::path::Path::new(p).exists()) { play_file(path); return; }
            play(Sound::Melodic, None);
        }
        _ if track(mode).is_some() => {
            // Not downloaded yet (first run, offline): the built-in melody stands in.
            match track(mode).map(path).filter(|p| p.exists()) {
                Some(p) => play_file(&p.to_string_lossy()),
                None => play(Sound::Melodic, None),
            }
        }
        _ => {
            let cell = if mode == Sound::Melodic { &MELODIC } else { &CHIME };
            let bytes = cell.get_or_init(|| synth(mode == Sound::Melodic));
            unsafe { let _ = PlaySoundW(PCWSTR(bytes.as_ptr() as *const u16), None, SND_MEMORY | SND_ASYNC | SND_NODEFAULT); }
        }
    }
}
