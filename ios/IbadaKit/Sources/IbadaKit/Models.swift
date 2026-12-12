import Foundation

public enum Prayer: Int, CaseIterable, Codable, Sendable {
    case fajr, chorouq, dhuhr, asr, maghrib, isha
    /// The five obligatory prayers; Chorouq (sunrise) is a marker.
    public static let obligatory: [Prayer] = [.fajr, .dhuhr, .asr, .maghrib, .isha]
}

public enum Method: String, CaseIterable, Codable, Sendable {
    case moroccoHabous, muslimWorldLeague, isna, ummAlQura, egyptian, karachi, gulfRegion,
         kuwait, qatar, singaporeMuis, uoifFrance, diyanetTurkey, moonsightingCommittee, dubai

    /// AlAdhan API method id.
    public var apiId: Int {
        switch self {
        case .karachi: 1
        case .isna: 2
        case .muslimWorldLeague: 3
        case .ummAlQura: 4
        case .egyptian: 5
        case .gulfRegion: 8
        case .kuwait: 9
        case .qatar: 10
        case .singaporeMuis: 11
        case .uoifFrance: 12
        case .diyanetTurkey: 13
        case .moonsightingCommittee: 15
        case .dubai: 16
        case .moroccoHabous: 21
        }
    }

    public var label: String {
        switch self {
        case .moroccoHabous: "Morocco (Habous)"
        case .muslimWorldLeague: "Muslim World League"
        case .isna: "ISNA (North America)"
        case .ummAlQura: "Umm Al-Qura (Makkah)"
        case .egyptian: "Egyptian Authority"
        case .karachi: "Karachi (UISK)"
        case .gulfRegion: "Gulf Region"
        case .kuwait: "Kuwait"
        case .qatar: "Qatar"
        case .singaporeMuis: "Singapore (MUIS)"
        case .uoifFrance: "France (UOIF)"
        case .diyanetTurkey: "Turkey (Diyanet)"
        case .moonsightingCommittee: "Moonsighting Committee"
        case .dubai: "Dubai"
        }
    }

    public static func forCountry(_ code: String) -> Method {
        switch code.uppercased() {
        case "MA": .moroccoHabous
        case "US", "CA": .isna
        case "SA": .ummAlQura
        case "FR": .uoifFrance
        case "TR": .diyanetTurkey
        case "EG": .egyptian
        case "AE": .dubai
        case "QA": .qatar
        case "KW": .kuwait
        case "PK", "IN", "BD": .karachi
        case "SG", "MY", "ID": .singaporeMuis
        case "GB": .moonsightingCommittee
        default: .muslimWorldLeague
        }
    }
}

public enum Source: String, Codable, Sendable { case habous, alAdhan, offline }

public enum Lang: String, Codable, CaseIterable, Sendable {
    case en, fr, ar
    public var isRTL: Bool { self == .ar }
}

/// A calendar date with no time zone attached. Day arithmetic only.
public struct YMD: Codable, Hashable, Comparable, Sendable {
    public var y: Int, m: Int, d: Int
    public init(_ y: Int, _ m: Int, _ d: Int) { self.y = y; self.m = m; self.d = d }

    /// Days since 1970-01-01 (Howard Hinnant's algorithm).
    public var days: Int {
        let yy = m <= 2 ? y - 1 : y
        let era = (yy >= 0 ? yy : yy - 399) / 400
        let yoe = yy - era * 400
        let mp = (m + 9) % 12
        let doy = (153 * mp + 2) / 5 + d - 1
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy
        return era * 146097 + doe - 719468
    }

    public init(days z0: Int) {
        let z = z0 + 719468
        let era = (z >= 0 ? z : z - 146096) / 146097
        let doe = z - era * 146097
        let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100)
        let mp = (5 * doy + 2) / 153
        let dd = doy - (153 * mp + 2) / 5 + 1
        let mm = mp < 10 ? mp + 3 : mp - 9
        self.init(yoe + era * 400 + (mm <= 2 ? 1 : 0), mm, dd)
    }

    public func adding(_ n: Int) -> YMD { YMD(days: days + n) }
    /// 0 = Monday ... 6 = Sunday.
    public var weekday: Int { ((days + 3) % 7 + 7) % 7 }
    public static func daysInMonth(_ y: Int, _ m: Int) -> Int {
        switch m {
        case 1, 3, 5, 7, 8, 10, 12: 31
        case 4, 6, 9, 11: 30
        default: (y % 4 == 0 && y % 100 != 0) || y % 400 == 0 ? 29 : 28
        }
    }
    public static func < (a: YMD, b: YMD) -> Bool { a.days < b.days }

    /// Today in the given time zone.
    public static func today(in tz: TimeZone = .current, now: Date = Date()) -> YMD {
        var cal = Calendar(identifier: .gregorian); cal.timeZone = tz
        let c = cal.dateComponents([.year, .month, .day], from: now)
        return YMD(c.year!, c.month!, c.day!)
    }

    /// The instant at `minute` past local midnight of this date.
    public func instant(minute: Int, tz: TimeZone = .current) -> Date {
        var cal = Calendar(identifier: .gregorian); cal.timeZone = tz
        let midnight = cal.date(from: DateComponents(year: y, month: m, day: d))!
        return midnight.addingTimeInterval(TimeInterval(minute * 60))
    }
}

public struct Hijri: Codable, Hashable, Sendable {
    public var day: Int, month: Int, year: Int
    /// The Moroccan 30th depends on the moon sighting.
    public var uncertain: Bool = false
    public init(day: Int, month: Int, year: Int, uncertain: Bool = false) {
        self.day = day; self.month = month; self.year = year; self.uncertain = uncertain
    }

    public static let namesAr = ["محرم", "صفر", "ربيع الأول", "ربيع الآخر", "جمادى الأولى", "جمادى الآخرة", "رجب", "شعبان", "رمضان", "شوال", "ذو القعدة", "ذو الحجة"]
    public static let namesLatn = ["Muharram", "Safar", "Rabi' al-Awwal", "Rabi' al-Akhir", "Jumada al-Ula", "Jumada al-Akhira", "Rajab", "Sha'ban", "Ramadan", "Shawwal", "Dhu al-Qi'dah", "Dhu al-Hijjah"]

    public func monthName(_ lang: Lang) -> String {
        let i = max(1, min(12, month)) - 1
        return lang == .ar ? Hijri.namesAr[i] : Hijri.namesLatn[i]
    }

    public func format(_ lang: Lang) -> String {
        if uncertain { return lang == .ar ? "29/30 \(monthName(lang)) \(year)" : "29/30 \(monthName(lang)) \(year) AH" }
        return lang == .ar ? "\(day) \(monthName(lang)) \(year)هـ" : "\(day) \(monthName(lang)) \(year) AH"
    }
}

/// One day of prayer times in minutes after local midnight.
public struct Day: Codable, Hashable, Sendable {
    public var date: YMD
    public var t: [Int]
    public var hijri: Hijri
    public var source: Source
    public init(date: YMD, t: [Int], hijri: Hijri, source: Source) { self.date = date; self.t = t; self.hijri = hijri; self.source = source }
    public func time(_ p: Prayer) -> Int { t[p.rawValue] }
    public func withOffsets(_ o: [Int]) -> Day {
        var c = self
        for i in 0..<6 { c.t[i] = ((t[i] + (i < o.count ? o[i] : 0)) % 1440 + 1440) % 1440 }
        return c
    }
}

public struct Location: Codable, Hashable, Sendable {
    public var morocco = true
    public var code = 58
    public var name = "Casablanca"
    public var nameAr = "الدار البيضاء"
    public var country = "Morocco"
    public var lat = 33.5731
    public var lon = -7.5898
    /// IANA zone of the place when known (geocoded places); offline times use it.
    public var tzId: String? = nil
    public var utcMin: Int? = nil
    public var method: Method = .moroccoHabous
    public var asrHanafi = false
    public var offsets = [0, 0, 0, 0, 0, 0]
    public init() {}
    public func display(_ lang: Lang) -> String { lang == .ar && !nameAr.isEmpty ? nameAr : name }
}

public struct Settings: Codable, Sendable, Equatable {
    public var location = Location()
    public var lang: Lang = .en
    public var hour24 = true
    public var alerts = [true, false, true, true, true, true]
    public var reminderMin = 15
    public var ramadanMode = true
    public var imsakMin = 10
    public var suhoorMin = 45
    public var fridayReminders = true
    public var adhkarReminders = false
    public var eventReminders = true
    public var adhanSound = true
    public init() {}

    // Tolerate settings saved by older versions: unknown keys use defaults.
    public init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        let d = Settings()
        location = try c.decodeIfPresent(Location.self, forKey: .location) ?? d.location
        lang = try c.decodeIfPresent(Lang.self, forKey: .lang) ?? d.lang
        hour24 = try c.decodeIfPresent(Bool.self, forKey: .hour24) ?? d.hour24
        alerts = try c.decodeIfPresent([Bool].self, forKey: .alerts) ?? d.alerts
        reminderMin = try c.decodeIfPresent(Int.self, forKey: .reminderMin) ?? d.reminderMin
        ramadanMode = try c.decodeIfPresent(Bool.self, forKey: .ramadanMode) ?? d.ramadanMode
        imsakMin = try c.decodeIfPresent(Int.self, forKey: .imsakMin) ?? d.imsakMin
        suhoorMin = try c.decodeIfPresent(Int.self, forKey: .suhoorMin) ?? d.suhoorMin
        fridayReminders = try c.decodeIfPresent(Bool.self, forKey: .fridayReminders) ?? d.fridayReminders
        adhkarReminders = try c.decodeIfPresent(Bool.self, forKey: .adhkarReminders) ?? d.adhkarReminders
        eventReminders = try c.decodeIfPresent(Bool.self, forKey: .eventReminders) ?? d.eventReminders
        adhanSound = try c.decodeIfPresent(Bool.self, forKey: .adhanSound) ?? d.adhanSound
    }
}

public func formatHM(_ minute: Int, hour24: Bool) -> String {
    let h = minute / 60, m = minute % 60
    if hour24 { return String(format: "%02d:%02d", h, m) }
    let h12 = h % 12 == 0 ? 12 : h % 12
    return String(format: "%d:%02d %@", h12, m, h < 12 ? "AM" : "PM")
}

public func parseHM(_ raw: String) -> Int? {
    let s = raw.trimmingCharacters(in: .whitespaces)
    guard let colon = s.firstIndex(of: ":") else { return nil }
    guard let h = Int(s[s.startIndex..<colon].trimmingCharacters(in: .whitespaces)) else { return nil }
    let rest = s[s.index(after: colon)...].prefix { $0.isNumber }.prefix(2)
    guard let m = Int(rest) else { return nil }
    return min(h, 23) * 60 + min(m, 59)
}
