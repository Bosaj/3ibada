# ۞ 3ibada (عبادة) — Native Windows 11 Salat Studio, Taskbar Pill & Lock Screen Widget

**Download page:** <https://bosaj.github.io/3ibada/> (direct download of the latest release, with install steps)

**3ibada** (`عبادة`) is a fast, ultra-lightweight, zero-battery-drain native Windows 11 desktop application and multi-widget suite inspired by **Salaat First** (*الصلاة أولا*). Built natively on **.NET 10 (WPF + Win32 + WinRT)** with **zero Electron/Chromium bloat**, it delivers official **Moroccan Ministry of Habous and Islamic Affairs** (`habous.gov.ma`) prayer timetables across all **190 Moroccan cities**, official Moroccan crescent moon-sighting Hijri dates, and worldwide prayer schedules (`AlAdhan API` + a 100% offline astronomical engine).

---

## ✨ Highlights

### 1. Four Integrated Native Windows 11 Surfaces
- **Windows 11 Taskbar Pill Widget**: Borderless, DPI-aware (`PerMonitorV2`) machined capsule anchored cleanly beside your Windows 11 system tray (`Shell_TrayWnd` / `TrayNotifyWnd`). Displays the Moroccan *Rub el Hizb* (`۞`) emblem, upcoming Salat, scheduled time, live countdown, and solar progress hairline. Automatically hides during fullscreen games or video playback.
- **Origin-Anchored Taskbar Flyout**: Clicking the taskbar pill pops open a snappy (`160ms` cubic ease-out) schedule card directly above the taskbar with today's 6 timings, Hijri crescent badge, and 1-click Lock Screen sync.
- **Windows 11 Lock Screen Live Widget**: Uses WinRT `Windows.System.UserProfile.LockScreen` + offscreen vector rendering to composite a glassmorphic *Salaat First* timetable card onto your Lock Screen wallpaper (safely backing up and restoring your original wallpaper on demand). Re-renders **only 6 times per day** at prayer transitions (`0.00%` continuous battery drain).
- **Pinnable Desktop Widget & Full Studio**: Translucent floating desktop companion card (with opacity control and click-through lock) paired with the full **3ibada Studio** featuring an interactive **Qibla Great-Circle Compass**, **30-day Monthly Timetable + CSV Export**, per-prayer **`± min` offsets**, synthesized **Moroccan Maqam Hijaz** Adhan chimes (or custom MP3/WAV), and full **English / Français / العربية (RTL)** localization.

### 2. Multi-Tier Salat & Hijri Pipeline (Morocco + Worldwide + Offline)
| Tier | Coverage | Source | Network Cost |
| :--- | :--- | :--- | :--- |
| **Tier 1 (Primary Morocco)** | All **190 Official Moroccan Cities** + Moon-Sighting Hijri | `habous.gov.ma/data/horaires-YYYY-MM.js` & `hijri.js` | **1 request / month** (disk-cached) |
| **Tier 2 (Worldwide & Future Months)** | Any city or coordinate on Earth (14 global conventions incl. Method `21` Morocco, MWL, UOIF, ISNA, Umm Al-Qura, Diyanet) | `api.aladhan.com/v1/calendar` + `Open-Meteo Geocoding` | **1 request / month** (disk-cached) |
| **Tier 3 (100% Offline Fallback)** | Global coordinates, Maliki/Shafi'i & Hanafi Asr, High-Latitude Seventh-of-Night rule, Great-Circle Qibla | Built-in `AstronomicalPrayerCalculator` | **Zero network** (`< 0.05 ms`) |

### 3. Engineered for Zero Battery Drain
- **Single Native Process**: ~20–38 MB working set when minimized to Taskbar/Desktop widgets (compared to 150–300 MB for WebView2/Electron apps).
- **Minute-Aligned Sleep Timer**: Sleeps until the exact start of each wall-clock minute (`60s` cadence -> `0.00%` idle CPU) when minimized, switching to `1s` tabular countdown only in the final 90 seconds before Adhan or while Studio/Flyout is open.
- **Modern Standby & Session Lock Aware**: Hooks `PowerModeChanged` and `SessionSwitch` to halt UI ticks completely while the screen is locked or suspended, recalculating immediately upon wake.

---

## 🚀 Build & Run

### Prerequisites
- Windows 10 / Windows 11 (`x64` or `ARM64`)
- [.NET 10 SDK](https://dotnet.microsoft.com/) (`10.0` with Windows Desktop workload)

### Run Tests
```powershell
dotnet test tests/Ibada.Tests/Ibada.Tests.csproj -c Release
```

### Build & Launch
```powershell
dotnet run --project src/Ibada.App/Ibada.App.csproj -c Release
```

### Publish Standalone Single-File Binary
```powershell
dotnet publish src/Ibada.App/Ibada.App.csproj -c Release -r win-x64 -o publish
.\publish\3ibada.exe
```

> **Tip:** Hold `Shift` + Left-Drag on the **Taskbar Pill** to slide it horizontally along your Windows 11 taskbar, or fine-tune its exact pixel offset inside **Taskbar & Lock Screen** settings.

---

## 🏛️ Architecture

```text
3ibada/
├── src/
│   ├── Ibada.Core/                  # Zero-UI portable Salat, Habous, AlAdhan & Qibla library
│   │   ├── Calculation/             # NOAA/Meeus solar coordinates, 14 conventions, Qibla Haversine
│   │   ├── Catalog/                 # All 190 official Habous cities (AR/FR/EN) + World presets
│   │   ├── Models/                  # Immutable domain records & settings schema
│   │   ├── Providers/               # Habous JS parser, AlAdhan client, Open-Meteo geocoder
│   │   ├── Services/                # Tiered cache/fallback orchestrator & countdown engine
│   │   └── Storage/                 # LocalAppData JSON settings & monthly timetable cache
│   └── Ibada.App/                   # Native Windows 11 WPF + Win32 + WinRT client
│       ├── Native/                  # 3-tier Shell_TrayWnd taskbar slot & fullscreen game detector
│       ├── Services/                # Eco-Timer coordinator, LockScreen compositor, Hijaz audio
│       ├── Themes/                  # Zellige Obsidian (dark) & Fès Alabaster (light) design tokens
│       └── Windows/                 # Studio, Taskbar Pill, Flyout, Desktop Card, Adhan Banner
└── tests/
    └── Ibada.Tests/                 # xUnit suite covering catalog, Habous, AlAdhan, Qibla & math
```

## 📄 License
MIT © Oussama Elhadji (`@Bosaj`)
