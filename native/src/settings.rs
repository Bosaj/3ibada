//! Settings persistence in %LOCALAPPDATA%\3ibada\settings.json.
use crate::model::Settings;
use std::path::PathBuf;

pub fn data_dir() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    base.join("3ibada")
}

pub fn cache_dir() -> PathBuf { data_dir().join("cache") }

fn path() -> PathBuf { data_dir().join("settings.json") }

pub fn load() -> Settings {
    // Tolerate a UTF-8 BOM: Windows editors and PowerShell 5 add one when saving.
    let mut s: Settings = std::fs::read_to_string(path()).ok().and_then(|t| serde_json::from_str(t.trim_start_matches('\u{feff}')).ok()).unwrap_or_default();
    // The school is the user's choice and wins over whatever the saved place says.
    if let Some(m) = s.madhab { s.location.asr_hanafi = m.hanafi_asr(); }
    s
}

pub fn save(s: &Settings) {
    let _ = std::fs::create_dir_all(data_dir());
    if let Ok(json) = serde_json::to_string_pretty(s) {
        let tmp = data_dir().join("settings.json.tmp");
        if std::fs::write(&tmp, json).is_ok() {
            let _ = std::fs::rename(&tmp, path());
        }
    }
}
