//! Adhan sound: a synthesised Hijaz-flavoured chime (no audio assets in the binary)
//! or a user file. WAV plays through PlaySound, MP3 and others through MCI.
use crate::model::Sound;
use crate::win::wide;
use std::f64::consts::PI;
use std::sync::OnceLock;
use windows::core::{w, PCWSTR};
use windows::Win32::Media::Audio::*;
use windows::Win32::Media::Multimedia::mciSendStringW;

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
            if let Some(path) = custom.filter(|p| std::path::Path::new(p).exists()) {
                stop();
                if path.to_lowercase().ends_with(".wav") {
                    let p = wide(path);
                    unsafe { let _ = PlaySoundW(PCWSTR(p.as_ptr()), None, SND_FILENAME | SND_ASYNC | SND_NODEFAULT); }
                } else {
                    let open = wide(&format!("open \"{path}\" alias adhan"));
                    unsafe {
                        let _ = mciSendStringW(PCWSTR(open.as_ptr()), None, None);
                        let _ = mciSendStringW(w!("play adhan"), None, None);
                    }
                }
                return;
            }
            play(Sound::Melodic, None);
        }
        Sound::Chime | Sound::Melodic => {
            let cell = if mode == Sound::Melodic { &MELODIC } else { &CHIME };
            let bytes = cell.get_or_init(|| synth(mode == Sound::Melodic));
            unsafe { let _ = PlaySoundW(PCWSTR(bytes.as_ptr() as *const u16), None, SND_MEMORY | SND_ASYNC | SND_NODEFAULT); }
        }
    }
}
