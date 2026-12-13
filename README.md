<img src="docs/logo-plate.svg" width="72" alt="3ibada logo: a Moroccan gate with a lamp hanging in its arch" align="right">

# 3ibada (عبادة)

**Download page:** <https://bosaj.github.io/3ibada/> (direct download of the latest release, with install steps)

> **Windows says "Windows protected your PC"?** The app is not code-signed yet, so SmartScreen does not know it. Click **More info → Run anyway**, or right-click the file → Properties → **Unblock**. Why this happens and how it will go away: wiki page *Installation*.

Next prayer time on your Windows taskbar. One small native program, written in Rust.

![3ibada Studio, Today tab: the sky band follows the current prayer period, with the sun's path and the next prayer](docs/screenshots/today-en-dark.png)

| | |
|---|---|
| Size | about 1 MB, a single `3ibada.exe` |
| Idle memory | about 14 MB working set (5.5 MB private) |
| Idle CPU | 0 ms over 30 s, measured |
| Data | Ministry of Habous timetable for 190 Moroccan cities, AlAdhan for the world, offline engine as backup |
| Languages | English, Français, العربية (Maghribi script), Español, Deutsch, Nederlands, Türkçe, Bahasa Indonesia |
| Windows | 11 tested. 10 expected. 8.1 possible, see the wiki |

The design follows the sky: the top band takes the colour of the current prayer period, with a zellige star pattern and the sun's path across the day. Arabic is set in a Maghribi-style script; one saffron marker shows the next prayer.

The mark is a *mishkat*, the niche for a lamp in the Verse of Light (24:35): a Moroccan pointed horseshoe arch inside its alfiz frame, with the light hanging where a mihrab lamp hangs. It is drawn from one geometry ([native/src/logo.rs](native/src/logo.rs)) for the window, the tray, the exe icon, the Store tiles and [docs/logo.svg](docs/logo.svg). No crescent, dome or minaret.

## Screenshots

| | |
|---|---|
| ![Practice: tasbih counter and prayer log](docs/screenshots/practice-en-dark.png) | ![Practice in Arabic, light theme](docs/screenshots/practice-ar-light.png) |
| ![Hadith of the day: Arabic beside the translation](docs/screenshots/hadith-en-dark.png) | ![Hadith in the Arabic interface](docs/screenshots/hadith-ar-light.png) |
| ![Adhan sound: recorded adhans and Qur'an recitation](docs/screenshots/sound-en-dark.png) | |
| ![Today in Arabic, Maghribi script](docs/screenshots/today-ar-dark.png) | ![Month with Hijri dates, events and the prayer log](docs/screenshots/month-en-light.png) |
| ![Qibla compass](docs/screenshots/qibla-en-dark.png) | ![Settings](docs/screenshots/settings-en-dark.png) |
| ![Today in Spanish](docs/screenshots/today-es-light.png) | ![Place search in French](docs/screenshots/place-fr-light.png) |

| Taskbar pill | Flyout | Desktop widget | Lock screen card |
|---|---|---|---|
| ![Taskbar pill](docs/screenshots/pill.png) | ![Flyout](docs/screenshots/flyout.png) | ![Desktop widget](docs/screenshots/widget.png) | ![Lock screen card](docs/screenshots/lockscreen.png) |

## What you get

- **Taskbar pill** beside the tray: next prayer, time, time left, progress line. It is see-through, so it sits on the taskbar like a native item and lights up on hover. Click for the flyout, Shift + drag to move. It hides only for a real full-screen app on the taskbar's monitor (not when you click the desktop, Start or Task View) and stays above the taskbar after you click it.
- **Flyout** with all six times and the Hijri date.
- **Make it yours**: choose what the taskbar pill shows (logo, prayer, time, countdown, Hijri date, progress line) and what the desktop widget shows (date, Hijri date, next prayer, times, sunrise, countdown), and the widget size.
- **Any taskbar**: the pill finds free room on the bar, whether icons are on the left or centred, buttons small or large, the bar auto-hides, sits on the side, or Windows is in a right-to-left language. When the bar is full it gets shorter instead of covering buttons.
- **Desktop widget**, pinnable, adjustable opacity.
- **Studio**: Today, Practice, Hadith, Month (with CSV export), Qibla compass, Place search, Settings.
- **Hadith**: the Forty Hadith of an-Nawawi, one a day, in Arabic beside a French, English or Turkish translation (English for the other languages). Step through all 42 with the arrows. Built into the exe, works offline.
- **Prayer log**: click a prayer on Today once its time has come to mark it prayed. Practice shows the last seven days, today's count and your streak of complete days; Month shows five dots per day. Stored only on your PC, in `log.json`.
- **Tasbih**: the after-prayer 33 · 33 · 34 sequence (SubhanAllah, Alhamdulillah, Allahu Akbar) or a free count in rounds of 33. Click the ring or press Space.
- **Motion**: tabs fade and settle in, the tab underline glides, switches slide, hover colours ease, marks pop, and the light rises in the logo when the window opens. Frames are drawn only while something moves, so idle CPU stays at 0; with Windows animation effects turned off, everything snaps.
- **Lock screen card**, drawn mid-screen at the side so it never covers the Windows 11 weather widget or status icons. Original picture is backed up and restorable.
- **Alerts**: banner and sound at the prayer time, silent reminder before it. The banner has a close button and a mute button, and stays on screen while an adhan plays so you can always stop it.
- **Adhans from around the world**: recorded at the Hassan II Mosque in Casablanca, the Masjid al-Haram in Mecca, the Prophet's Mosque in Medina, and in Shalkar, Kazakhstan; by Sabah Fakhri and Aaqib Azeez; a wax-cylinder recording from the Hijaz in the late 1800s; a calm voice; or Al-Fatiha recited by Mishary Alafasy. Also the built-in Hijaz melody, a chime, your own file, or silence. Fajr can have its own adhan, such as the Fajr adhan of Malmö Mosque with "as-salatu khayrun min an-nawm". Recordings are downloaded once when you choose them (1 to 5 MB) and then play offline. They are public domain, CC0, CC BY or CC BY-SA; credits are in the app and in sounds/CREDITS.md.
- **Ramadan mode**: suhoor and imsak reminders, iftar alert, imsak/iftar strip on Today.
- **Islamic calendar**: Eid, Arafah, Ashura, Mawlid, Isra, white days in the Month view; reminder on the eve.
- **Friday and adhkar**: Surat al-Kahf and Jumu'a reminders, optional morning and evening adhkar.
- **Your fonts**: pick any installed font for Arabic and for Latin names, or load a .ttf/.otf file; every font is previewed in its own face.
- **Pictures**: a header photo of a great mosque (the Kaaba, the Prophet's Mosque, al-Aqsa, Hassan II, Koutoubia, Kairouan, Sultan Ahmed, Sheikh Zayed, Badshahi, the Alhambra, Córdoba), one per day or one you choose, optionally on the lock screen too. Photos come from Wikimedia Commons under open licences, are downloaded on demand and credited in the app.
- **Keyboard**: Win+Alt+P opens the flyout from anywhere; in the Studio 1-7, Ctrl+Tab, arrows (also to step through hadith), Esc, and Space to count on Practice.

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

[MIT](LICENSE), Oussama Elhadji (`@Bosaj`). Fonts, hadith text, photos and adhan recordings keep their own open licences: see [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

## Code signing

Free code signing provided by [SignPath.io](https://about.signpath.io), certificate by [SignPath Foundation](https://signpath.org) (application in progress). Release builds are made by GitHub Actions from this repository. See [CODE_SIGNING.md](CODE_SIGNING.md).
