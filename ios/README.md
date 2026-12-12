# 3ibada for iPhone

SwiftUI app plus WidgetKit widgets. Same prayer-time engine and design as the Windows app.

**Status: written but not yet compiled.** It was written on Windows, where Xcode isn't available. Expect a first pass of small compile fixes on a Mac.

## What it has

- **Today**: next prayer, live countdown, progress, six times, Ramadan strip (imsak, iftar), next Islamic event.
- **Month**: whole month with Hijri dates and event markers.
- **Qibla**: a live compass that turns with the phone, with a haptic tap when you face the Kaaba.
- **Place**: 190 official Moroccan cities (Habous), world presets, city search through Apple's geocoder, and "Use my location" (inside Morocco it picks the nearest Habous city).
- **Settings**: language (full right-to-left layout in Arabic), 24-hour clock, alerts per prayer, reminders, Ramadan mode, Friday (al-Kahf, Jumu'a), adhkar, event eves, method, Asr school, minute adjustments.
- **Notifications**: the next 60 alerts are scheduled locally. That is iOS's limit; the list is rebuilt each time the app opens.
- **Widgets**: home screen (small, medium) and **Lock Screen** (rectangular, circular, inline). On iPhone the lock screen widget is a real system widget, so the image trick from Windows is not needed.

## Layout

```text
ios/
├── IbadaKit/      Swift package: models, Habous/AlAdhan parsers, offline engine, events, strings, tests
├── App/           SwiftUI app
├── Widgets/       WidgetKit extension
└── project.yml    XcodeGen spec (generates Ibada.xcodeproj)
```

App and widgets share settings and cached timetables through the App Group `group.com.bosaj.ibada`.

## Build on a Mac

1. Install Xcode 15 or later and XcodeGen: `brew install xcodegen`.
2. In `ios/`, set `DEVELOPMENT_TEAM` in `project.yml` to your Apple team id.
3. Run `xcodegen`, then open `Ibada.xcodeproj`.
4. In **Signing & Capabilities**, check the App Group on both targets. Xcode creates it on first build.
5. Add an `AppIcon` (1024x1024) to an asset catalog in `App/`. The star from `packaging/msix/make-assets.ps1` can be reused at that size.
6. Run the core tests: `cd IbadaKit && swift test`.
7. Run on a device to test the compass and notifications. The simulator has no compass.

Optional: add `adhan.caf` (under 30 seconds) to the app bundle. It is then used as the notification sound for prayer times.

## Publish on the App Store

1. Join the **Apple Developer Program** (99 USD per year): <https://developer.apple.com/programs/>.
2. In **App Store Connect**, create the app with bundle id `com.bosaj.ibada`, primary language and category (Lifestyle or Reference).
3. Privacy: set **Data Not Collected**. Location is used on the device only. Privacy policy URL: the GitHub link to `PRIVACY.md`.
4. Screenshots: 6.9-inch and 6.5-inch iPhone sizes, plus iPad if you keep iPad support (`TARGETED_DEVICE_FAMILY` `1,2`).
5. In Xcode: **Product → Archive → Distribute App → App Store Connect**. Test through TestFlight first.
6. Submit for review. Review usually takes one to two days.

Review notes worth adding: the app downloads public prayer timetables from the Moroccan Ministry of Habous and AlAdhan, and asks for location only when the user taps "Use my location".
