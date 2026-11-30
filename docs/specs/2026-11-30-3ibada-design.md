# 3ibada (عبادة) — Native Windows Salat Desktop App, Taskbar Pill & Lock Screen Widget

## 1. Intent & Goals
**3ibada** (`عبادة`) is an ultra-lightweight, zero-battery-drain native Windows 11 desktop application and multi-widget suite inspired by **Salaat First** (*الصلاة أولا*). It delivers exact **Moroccan Ministry of Habous and Islamic Affairs** (`habous.gov.ma`) timetables across all **190 Moroccan cities**—including official Moroccan moon-sighting Hijri dates—alongside **worldwide prayer times** (`AlAdhan API` + a built-in 100% offline astronomical calculation engine).

### Core Goals
- **Native Windows 11 Taskbar Widget**: Borderless, DPI-aware Win32-anchored pill docked cleanly inside `Shell_TrayWnd` beside `TrayNotifyWnd`, displaying the Rub el Hizb geometric emblem, upcoming Salat name, prayer time, live countdown, and solar progress bar. Clicking opens an origin-anchored Windows 11 Flyout card. Automatically hides during fullscreen games or video playback.
- **Native Windows 11 Lock Screen Widget**: Uses WinRT `Windows.System.UserProfile.LockScreen` + high-DPI Skia/WPF offscreen card rendering to composite a glassmorphic Salaat First schedule widget onto a copy of the user's Lock Screen wallpaper (preserving and restoring the original wallpaper on toggle-off), updating **only 6 times per day** at prayer transitions (`0.00%` continuous CPU/battery cost), paired with Lock-Screen-visible Windows Toast notifications.
- **Pinnable Desktop Widget**: Translucent floating Salaat First-style desktop card with position persistence, opacity control, and click-through lock mode.
- **Full Studio Desktop App**: Architectural *Zellige Obsidian & Sahara Gold* (dark) and *Fès Alabaster* (light) design system with Next-Prayer hero countdown, 6-time daily schedule with per-prayer alerts and `± min` fine-tuning, 190-city trilingual Morocco directory (`AR / FR / EN`) + Worldwide city search (`Open-Meteo Geocoding`), 14 global conventions, Qibla Great-Circle compass & Makkah distance, 30-day Monthly Timetable, and Battery Eco-Telemetry.
- **Strict Zero-Battery Architecture**:
  - Single native `.NET 10` (`net10.0-windows10.0.22621.0`) process—no Electron, no Chromium/WebView2 renderer processes.
  - Monthly schedule disk caching (`%LOCALAPPDATA%\3ibada\cache\`) -> **1 network request per month**.
  - Adaptive timer cadence: `60s` minute-aligned timer when minimized to Taskbar/Desktop Widget (`0.00%` idle CPU), switching to `1s` precision only during the final 60s before Adhan or while the interactive Studio/Flyout is visible; pauses visual work when workstation locks or enters Modern Standby (`PowerModeChanged` / `SessionSwitch`).

### Non-Goals & Anti-Goals
- **No Chromium/WebView2 runtime**: Never spawn multi-process browser engines for a persistent tray/taskbar utility.
- **No continuous 60fps idle loops or polling**: Never wake the CPU every frame or poll network APIs every minute.
- **No UAC/Admin requirement**: Must run, dock on taskbar, update lock screen, and configure startup cleanly under standard user permissions on Windows 11 Home (`Build 26300`).

## 2. Data & API Architecture (Salaat First Parity)
1. **Tier 1 — Official Morocco Habous (`habous.gov.ma`)**:
   - Monthly data feed: `https://www.habous.gov.ma/data/horaires-{YYYY}-{MM}.js` (`190` official Moroccan cities, GMT legal time per Decree `2.26.530`).
   - Official Moroccan Hijri crescent announcements: `https://www.habous.gov.ma/data/hijri.js`.
2. **Tier 2 — Worldwide & Future-Month API (`api.aladhan.com/v1`)**:
   - Monthly city/coordinate calendar (`calendar/{YYYY}/{MM}`) supporting Method `21` (Morocco Ministry of Habous), `3` (MWL), `2` (ISNA), `4` (Umm Al-Qura), `12` (UOIF France), `13` (Diyanet Turkey), `5` (Egyptian), `1` (Karachi), `8` (Gulf), `16` (Dubai), `9` (Kuwait), `10` (Qatar), `11` (Singapore), `15` (Moonsighting).
   - Worldwide city search via `https://geocoding-api.open-meteo.com/v1/search` + offline preset world capitals & holy cities (`Makkah`, `Madinah`, `Al-Quds`, `Paris`, `London`, `Istanbul`, `Cairo`, `Dubai`, `New York`, `Montreal`, `Madrid`, `Brussels`, `Amsterdam`, `Riyadh`, `Jakarta`, `Kuala Lumpur`, `Tokyo`).
3. **Tier 3 — 100% Offline Astronomical Engine (`AstronomicalPrayerCalculator`)**:
   - High-precision solar declination & equation-of-time model computing `Fajr`, `Chorouq (Sunrise)`, `Dhuhr`, `Asr` (Standard shadow factor `1` & Hanafi `2`), `Maghrib`, `Isha`, Great-Circle `Qibla` bearing to Kaaba (`21.422487° N, 39.826206° E`), distance in km, and tabular/Umm al-Qura Hijri fallback with zero internet.
