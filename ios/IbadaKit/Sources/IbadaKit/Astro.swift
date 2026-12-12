import Foundation

/// Offline prayer times (NOAA / Meeus low-precision solar position). Same maths as `native/src/astro.rs`.
public enum Astro {
    struct Params { var fajr: Double; var isha: Double; var ishaFixed: Double?; var dhuhrExtra: Double; var maghribExtra: Double }

    static func params(_ m: Method) -> Params {
        switch m {
        case .moroccoHabous: Params(fajr: 19, isha: 17, ishaFixed: nil, dhuhrExtra: 5, maghribExtra: 4)
        case .muslimWorldLeague: Params(fajr: 18, isha: 17, ishaFixed: nil, dhuhrExtra: 1, maghribExtra: 0)
        case .isna: Params(fajr: 15, isha: 15, ishaFixed: nil, dhuhrExtra: 1, maghribExtra: 0)
        case .ummAlQura: Params(fajr: 18.5, isha: 0, ishaFixed: 90, dhuhrExtra: 1, maghribExtra: 0)
        case .egyptian: Params(fajr: 19.5, isha: 17.5, ishaFixed: nil, dhuhrExtra: 1, maghribExtra: 0)
        case .karachi: Params(fajr: 18, isha: 18, ishaFixed: nil, dhuhrExtra: 1, maghribExtra: 0)
        case .gulfRegion: Params(fajr: 19.5, isha: 0, ishaFixed: 90, dhuhrExtra: 1, maghribExtra: 0)
        case .kuwait: Params(fajr: 18, isha: 17.5, ishaFixed: nil, dhuhrExtra: 1, maghribExtra: 0)
        case .qatar: Params(fajr: 18, isha: 0, ishaFixed: 90, dhuhrExtra: 1, maghribExtra: 0)
        case .singaporeMuis: Params(fajr: 20, isha: 18, ishaFixed: nil, dhuhrExtra: 1, maghribExtra: 0)
        case .uoifFrance: Params(fajr: 12, isha: 12, ishaFixed: nil, dhuhrExtra: 1, maghribExtra: 0)
        case .diyanetTurkey: Params(fajr: 18, isha: 17, ishaFixed: nil, dhuhrExtra: 5, maghribExtra: 2)
        case .moonsightingCommittee: Params(fajr: 18, isha: 18, ishaFixed: nil, dhuhrExtra: 5, maghribExtra: 3)
        case .dubai: Params(fajr: 18.2, isha: 18.2, ishaFixed: nil, dhuhrExtra: 3, maghribExtra: 3)
        }
    }

    static func rad(_ d: Double) -> Double { d * .pi / 180 }
    static func deg(_ r: Double) -> Double { r * 180 / .pi }
    static func fix(_ a: Double, _ n: Double) -> Double { let x = a - n * (a / n).rounded(.down); return x < 0 ? x + n : x }

    static func julianDay(_ y0: Int, _ m0: Int, _ d: Int) -> Double {
        var y = y0, m = m0
        if m <= 2 { y -= 1; m += 12 }
        let a = y / 100, b = 2 - a + a / 4
        return (365.25 * Double(y + 4716)).rounded(.down) + (30.6001 * Double(m + 1)).rounded(.down) + Double(d + b) - 1524.5
    }

    static func solar(_ jd: Double) -> (decl: Double, eq: Double) {
        let d = jd - 2451545.0
        let g = fix(357.529 + 0.98560028 * d, 360)
        let q = fix(280.459 + 0.98564736 * d, 360)
        let l = fix(q + 1.915 * sin(rad(g)) + 0.020 * sin(rad(2 * g)), 360)
        let e = 23.439 - 0.00000036 * d
        let ra = fix(deg(atan2(cos(rad(e)) * sin(rad(l)), cos(rad(l)))) / 15, 24)
        let decl = deg(asin(sin(rad(e)) * sin(rad(l))))
        var eq = q / 15 - ra
        if eq > 12 { eq -= 24 }
        if eq < -12 { eq += 24 }
        return (decl, eq)
    }

    static func angleOffset(_ lat: Double, _ decl: Double, _ alt: Double) -> Double {
        let num = sin(rad(alt)) - sin(rad(lat)) * sin(rad(decl))
        let den = cos(rad(lat)) * cos(rad(decl))
        return deg(acos(max(-1, min(1, num / den)))) / 15
    }

    static func angleOffsetSafe(_ lat: Double, _ decl: Double, _ alt: Double, _ fallback: Double) -> Double {
        let num = sin(rad(alt)) - sin(rad(lat)) * sin(rad(decl))
        let ratio = num / (cos(rad(lat)) * cos(rad(decl)))
        let sun = angleOffset(lat, decl, -0.833)
        let reachable = (-1.0...1.0).contains(ratio)
        if !reachable || abs(lat) >= 48.5 {
            return reachable ? min(deg(acos(ratio)) / 15, sun + fallback) : sun + fallback
        }
        return deg(acos(ratio)) / 15
    }

    static func minutes(_ hours: Double) -> Int {
        let n = fix(hours + 0.5 / 60, 24)
        let h = n.rounded(.down)
        let m = ((n - h) * 60).rounded(.down)
        return Int(max(0, min(23, h))) * 60 + Int(max(0, min(59, m)))
    }

    /// UTC offset in hours of the place on that date.
    static func utcOffset(_ loc: Location, _ date: YMD, deviceZone: TimeZone) -> Double {
        let noon = date.instant(minute: 720, tz: TimeZone(identifier: "UTC")!)
        // Morocco's legal time changes by decree; the phone's zone tracks it.
        if loc.morocco { return Double((TimeZone(identifier: "Africa/Casablanca") ?? deviceZone).secondsFromGMT(for: noon)) / 3600 }
        if let id = loc.tzId, let tz = TimeZone(identifier: id) { return Double(tz.secondsFromGMT(for: noon)) / 3600 }
        if let m = loc.utcMin { return Double(m) / 60 }
        return (loc.lon / 15).rounded()
    }

    public static func day(_ date: YMD, _ loc: Location, deviceZone: TimeZone = .current) -> Day {
        let hijri = HijriCalendar.fromGregorian(date, adjust: loc.morocco ? -1 : 0)
        let tz = utcOffset(loc, date, deviceZone: deviceZone)
        let p = params(loc.method)
        let (lat, lon) = (loc.lat, loc.lon)
        let jd = julianDay(date.y, date.m, date.d) - lon / (15 * 24)
        let (decl, eq) = solar(jd + 0.5)
        let transit = 12 + tz - lon / 15 - eq
        let sun = angleOffset(lat, decl, -0.833)
        let sunrise = transit - sun, sunset = transit + sun
        let night = 24 - (sunset - sunrise)
        let fajr = transit - angleOffsetSafe(lat, decl, -p.fajr, night * (p.fajr / 60))
        let dhuhr = transit + p.dhuhrExtra / 60
        let maghrib = sunset + p.maghribExtra / 60
        let shadow = loc.asrHanafi ? 2.0 : 1.0
        let asrAlt = deg(atan(1 / (shadow + tan(rad(abs(lat - decl))))))
        let asr = transit + angleOffset(lat, decl, asrAlt)
        let isha: Double
        if var fixed = p.ishaFixed {
            if loc.method == .ummAlQura && hijri.month == 9 { fixed = 120 }
            isha = maghrib + fixed / 60
        } else {
            isha = transit + angleOffsetSafe(lat, decl, -p.isha, night * (p.isha / 60))
        }
        let d = Day(date: date, t: [fajr, sunrise, dhuhr, asr, maghrib, isha].map(minutes), hijri: hijri, source: .offline)
        return d.withOffsets(loc.offsets)
    }
}

public enum HijriCalendar {
    /// Umm al-Qura calendar from Foundation (fallback only: Morocco uses Habous announcements).
    public static func fromGregorian(_ date: YMD, adjust: Int = 0) -> Hijri {
        var greg = Calendar(identifier: .gregorian); greg.timeZone = TimeZone(identifier: "UTC")!
        var isl = Calendar(identifier: .islamicUmmAlQura); isl.timeZone = TimeZone(identifier: "UTC")!
        let d = date.adding(adjust)
        let instant = greg.date(from: DateComponents(year: d.y, month: d.m, day: d.d, hour: 12))!
        let c = isl.dateComponents([.year, .month, .day], from: instant)
        return Hijri(day: c.day ?? 1, month: c.month ?? 1, year: c.year ?? 1448)
    }
}

public struct Qibla: Sendable {
    public let bearing: Double, distanceKm: Double, cardinal: String

    public static func compute(lat: Double, lon: Double) -> Qibla {
        let kLat = 21.422487, kLon = 39.826206
        let p1 = lat * .pi / 180, p2 = kLat * .pi / 180, dl = (kLon - lon) * .pi / 180
        let y = sin(dl), x = cos(p1) * tan(p2) - sin(p1) * cos(dl)
        let bearing = (atan2(y, x) * 180 / .pi + 360).truncatingRemainder(dividingBy: 360)
        let a = pow(sin((p2 - p1) / 2), 2) + cos(p1) * cos(p2) * pow(sin(dl / 2), 2)
        let c = 2 * atan2(sqrt(a), sqrt(max(0, 1 - a)))
        let dirs = ["N", "NNE", "NE", "ENE", "E", "ESE", "SE", "SSE", "S", "SSW", "SW", "WSW", "W", "WNW", "NW", "NNW"]
        return Qibla(bearing: (bearing * 10).rounded() / 10, distanceKm: (6371.0088 * c).rounded(), cardinal: dirs[Int((bearing / 22.5).rounded()) % 16])
    }
}
