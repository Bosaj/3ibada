# 3ibada (عبادة)

**Download page:** <https://bosaj.github.io/3ibada/> (direct download of the latest release, with install steps)

Next prayer time on your Windows taskbar. One small native program, written in Rust.

| | |
|---|---|
| Size | about 0.6 MB, a single `3ibada.exe` |
| Idle memory | about 14 MB working set (5.5 MB private) |
| Idle CPU | 0 ms over 30 s, measured |
| Data | Ministry of Habous timetable for 190 Moroccan cities, AlAdhan for the world, offline engine as backup |
| Languages | English, Français, العربية |
| Windows | 11 tested. 10 expected. 8.1 possible, see the wiki |

The design is a railway departures board: flat paper or ink, hairline rules, tabular numerals, one saffron marker on the next prayer. No glass, no gradients, no animation.

## What you get

- **Taskbar pill** beside the tray: next prayer, time, time left, progress line. Click for the flyout, Shift + drag to move.
- **Flyout** with all six times and the Hijri date.
- **Desktop widget**, pinnable, adjustable opacity.
- **Studio**: Today, Month (with CSV export), Qibla compass, Place search, Settings.
- **Lock screen card**, drawn mid-screen at the side so it never covers the Windows 11 weather widget or status icons. Original picture is backed up and restorable.
- **Alerts**: banner and adhan sound at the prayer time, silent reminder before it.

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
src/        first version, .NET 10 WPF (kept for reference)
tests/      tests of the .NET version
docs/       original design spec and plan
```

## Status

Not in version 2 yet: a tested Windows 10 run, a Windows 8.1 build, a fully mirrored right-to-left Studio. See the Roadmap page.

## License

MIT, Oussama Elhadji (`@Bosaj`)
