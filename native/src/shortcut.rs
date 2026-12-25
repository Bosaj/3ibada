//! Start menu and desktop shortcuts for the portable exe. There is no installer, so the
//! app offers to make them itself, and keeps them pointing at the exe if it is moved.
//! The MSIX package gets its Start menu entry from Windows, so none of this applies there.
use std::path::{Path, PathBuf};
use windows::core::{Interface, GUID, PCWSTR};
use windows::Win32::System::Com::*;
use windows::Win32::UI::Shell::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Place { StartMenu, Desktop }

const NAME: &str = "3ibada.lnk";

fn wide(s: &str) -> Vec<u16> { s.encode_utf16().chain(Some(0)).collect() }

fn known_folder(id: &GUID) -> Option<PathBuf> {
    unsafe {
        let p = SHGetKnownFolderPath(id, KNOWN_FOLDER_FLAG(0), None).ok()?;
        let s = p.to_string().ok();
        CoTaskMemFree(Some(p.0 as *const _));
        s.map(PathBuf::from)
    }
}

/// Where the shortcut for `place` lives (Start menu: the user's own Programs folder).
pub fn path(place: Place) -> Option<PathBuf> {
    let dir = known_folder(match place { Place::StartMenu => &FOLDERID_Programs, Place::Desktop => &FOLDERID_Desktop })?;
    Some(dir.join(NAME))
}

pub fn exists(place: Place) -> bool { path(place).is_some_and(|p| p.exists()) }

/// Run `f` on a short-lived thread with its own COM apartment, so the caller's thread
/// (the UI thread, or one already in another apartment) is never affected.
fn with_com<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> Option<T> {
    std::thread::spawn(move || {
        unsafe { let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED); }
        let r = f();
        unsafe { CoUninitialize(); }
        r
    })
    .join()
    .ok()
}

fn write_link(lnk: &Path, exe: &Path) -> windows::core::Result<()> {
    unsafe {
        let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
        let exe_w = wide(&exe.to_string_lossy());
        link.SetPath(PCWSTR(exe_w.as_ptr()))?;
        if let Some(dir) = exe.parent() {
            let dir_w = wide(&dir.to_string_lossy());
            link.SetWorkingDirectory(PCWSTR(dir_w.as_ptr()))?;
        }
        link.SetIconLocation(PCWSTR(exe_w.as_ptr()), 0)?;
        let desc = wide("3ibada - prayer times");
        link.SetDescription(PCWSTR(desc.as_ptr()))?;
        let file: IPersistFile = link.cast()?;
        let lnk_w = wide(&lnk.to_string_lossy());
        file.Save(PCWSTR(lnk_w.as_ptr()), true)
    }
}

fn read_target(lnk: &Path) -> Option<PathBuf> {
    unsafe {
        let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).ok()?;
        let file: IPersistFile = link.cast().ok()?;
        let lnk_w = wide(&lnk.to_string_lossy());
        file.Load(PCWSTR(lnk_w.as_ptr()), STGM_READ).ok()?;
        let mut buf = [0u16; 1024];
        link.GetPath(&mut buf, std::ptr::null_mut(), SLGP_RAWPATH.0 as u32).ok()?;
        let n = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        (n > 0).then(|| PathBuf::from(String::from_utf16_lossy(&buf[..n])))
    }
}

/// Create (or refresh) the shortcut to the running exe. True on success.
pub fn create(place: Place) -> bool {
    let (Some(lnk), Ok(exe)) = (path(place), std::env::current_exe()) else { return false };
    if let Some(dir) = lnk.parent() { let _ = std::fs::create_dir_all(dir); }
    with_com(move || write_link(&lnk, &exe).is_ok()).unwrap_or(false)
}

/// Remove the shortcut, only if it is ours (it points at a file named 3ibada.exe).
pub fn remove(place: Place) {
    let Some(lnk) = path(place) else { return };
    if !lnk.exists() { return; }
    let l = lnk.clone();
    let ours = with_com(move || read_target(&l)).flatten().is_none_or(|t| is_3ibada(&t));
    if ours { let _ = std::fs::remove_file(&lnk); }
}

fn is_3ibada(p: &Path) -> bool {
    p.file_name().is_some_and(|n| n.to_string_lossy().eq_ignore_ascii_case("3ibada.exe"))
}

/// When the exe was moved, point existing shortcuts at its new place. A shortcut whose
/// target still exists is left alone, so a second copy run from Downloads changes nothing.
pub fn repair() {
    let Ok(exe) = std::env::current_exe() else { return };
    for place in [Place::StartMenu, Place::Desktop] {
        let Some(lnk) = path(place) else { continue };
        if !lnk.exists() { continue; }
        let (l, e) = (lnk.clone(), exe.clone());
        with_com(move || {
            match read_target(&l) {
                Some(t) if t == e || t.exists() || !is_3ibada(&t) => {}
                _ => { let _ = write_link(&l, &e); }
            }
        });
    }
}
