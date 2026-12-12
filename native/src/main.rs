#![cfg_attr(not(test), windows_subsystem = "windows")]

mod aladhan;
mod app;
mod astro;
mod catalog;
mod cities;
mod countdown;
mod gfx;
mod events;
mod habous;
mod hijri;
mod i18n;
mod i18n_extra;
mod lockscreen;
mod model;
mod pictures;
mod package;
mod qibla;
mod schedule;
mod settings;
mod shell;
mod sound;
mod studio;
mod time;
mod uia;
mod tray;
mod views;
mod win;

#[cfg(not(test))]
fn main() {
    use windows::core::w;
    use windows::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS};
    use windows::Win32::System::Threading::CreateMutexW;
    use windows::Win32::UI::WindowsAndMessaging::{FindWindowW, PostMessageW};

    let background = std::env::args().any(|a| a == "--background") || package::launched_by_startup_task();
    let first_run = !settings::data_dir().join("settings.json").exists();

    // One instance only: a second launch just asks the first to show its window.
    let _guard = unsafe { CreateMutexW(None, true, w!("Local\\3ibada.single")) };
    if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
        unsafe {
            if let Ok(existing) = FindWindowW(w!("Ibada.Core"), windows::core::PCWSTR::null()) {
                let _ = PostMessageW(Some(existing), app::WM_SHOW_STUDIO, Default::default(), Default::default());
            }
        }
        return;
    }

    uia::init();
    app::init(first_run);
    shell::run(background, first_run);
}

#[cfg(test)]
fn main() {}
