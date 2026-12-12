# 3ibada (عبادة)

**Download page:** <https://bosaj.github.io/3ibada/> (direct download of the latest release, with install steps)

Next prayer time on your Windows taskbar. One small native program, written in Rust.

![3ibada Studio, Today tab: the sky band follows the current prayer period, with the sun's path and the next prayer](docs/screenshots/today-en-dark.png)

| | |
|---|---|
| Size | about 0.6 MB, a single `3ibada.exe` |
| Idle memory | about 14 MB working set (5.5 MB private) |
| Idle CPU | 0 ms over 30 s, measured |
| Data | Ministry of Habous timetable for 190 Moroccan cities, AlAdhan for the world, offline engine as backup |
| Languages | English, Français, العربية (Maghribi script), Español, Deutsch, Nederlands, Türkçe, Bahasa Indonesia |
| Windows | 11 tested. 10 expected. 8.1 possible, see the wiki |

The design follows the sky: the top band takes the colour of the current prayer period, with a zellige star pattern and the sun's path across the day. Arabic is set in a Maghribi-style script; one saffron marker shows the next prayer.

## Screenshots

| | |
|---|---|
| ![Today in Arabic, Maghribi script](docs/screenshots/today-ar-light.png) | ![Month with Hijri dates and events](docs/screenshots/month-en-light.png) |
| ![Qibla compass](docs/screenshots/qibla-en-dark.png) | ![Settings](docs/screenshots/settings-en-dark.png) |
| ![Today in Spanish](docs/screenshots/today-es-light.png) | ![Place search in French](docs/screenshots/place-fr-light.png) |

| Taskbar pill | Flyout | Desktop widget | Lock screen card |
|---|---|---|---|
| ![Taskbar pill](docs/screenshots/pill.png) | ![Flyout](docs/screenshots/flyout.png) | ![Desktop widget](docs/screenshots/widget.png) | ![Lock screen card](docs/screenshots/lockscreen.png) |

## What you get

- **Taskbar pill** beside the tray: next prayer, time, time left, progress line. Click for the flyout, Shift + drag to move.
- **Flyout** with all six times and the Hijri date.
- **Desktop widget**, pinnable, adjustable opacity.
- **Studio**: Today, Month (with CSV export), Qibla compass, Place search, Settings.
- **Lock screen card**, drawn mid-screen at the side so it never covers the Windows 11 weather widget or status icons. Original picture is backed up and restorable.
- **Alerts**: banner and adhan sound at the prayer time, silent reminder before it.
- **Ramadan mode**: suhoor and imsak reminders, iftar alert, imsak/iftar strip on Today.
- **Islamic calendar**: Eid, Arafah, Ashura, Mawlid, Isra, white days in the Month view; reminder on the eve.
- **Friday and adhkar**: Surat al-Kahf and Jumu'a reminders, optional morning and evening adhkar.
- **Your fonts**: pick any installed font for Arabic and for Latin names, or load a .ttf/.otf file; every font is previewed in its own face.
- **Pictures**: a header photo of a great mosque (the Kaaba, the Prophet's Mosque, al-Aqsa, Hassan II, Koutoubia, Kairouan, Sultan Ahmed, Sheikh Zayed, Badshahi, the Alhambra, Córdoba), one per day or one you choose, optionally on the lock screen too. Photos come from Wikimedia Commons under open licences, are downloaded on demand and credited in the app.
- **Keyboard**: Win+Alt+P opens the flyout from anywhere; in the Studio 1-5, Ctrl+Tab, arrows, Esc.

## Microsoft Store (MSIX)

```powershell
.\packaging\msix\build-msix.ps1 -Sign      # local test package in dist\
```

The step-by-step Store guide is the wiki page **Microsoft Store**.

## iPhone

`ios/` holds the SwiftUI app with home screen and Lock Screen widgets. It needs a Mac with Xcode to build; see `ios/README.md`.

## Build and run

```powershell
cd native
cargo test
cargo build --release
.\target\release\3ibada.exe
```

Needs Rust and the Visual Studio C++ Build Tools. Flags: `--background`, `--tab=<today|month|qibla|place|settings>`, `--flyout`.

## Documentation

The full guide is in the project wiki (`3ibada.wiki`): installation, features, data sources, performance, Windows compatibility, design system, architecture, troubleshooting and roadmap.

## Repository layout

```text
native/     Rust version 2 (current)
packaging/  MSIX package for the Microsoft Store
ios/        iPhone app (SwiftUI + WidgetKit)
src/        first version, .NET 10 WPF (kept for reference)
tests/      tests of the .NET version
docs/       original design spec and plan
```

## Status

Not in version 2 yet: a tested Windows 10 run, a Windows 8.1 build, a fully mirrored right-to-left Studio. See the Roadmap page.

## Fonts

Arabic is set in **Bouazzi Maghribi** by Alef Type Foundry ([source](https://github.com/aleftypefoundry/bouazzi-maghribi)), embedded in the exe under the SIL Open Font License 1.1 (`native/res/fonts/OFL.txt`). On Windows older than 10 version 1703, Aldhabi is used instead.

## License

MIT, Oussama Elhadji (`@Bosaj`)
