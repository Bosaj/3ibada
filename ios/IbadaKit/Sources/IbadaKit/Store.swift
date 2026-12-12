import Foundation

/// Shared storage for the app and its widgets (App Group container), plus the tiered
/// schedule source: disk cache, Habous, AlAdhan, then the offline engine.
public final class Store: @unchecked Sendable {
    public static let appGroup = "group.com.bosaj.ibada"
    public static let shared = Store()

    public let dir: URL
    private let lock = NSLock()
    private var memory: [String: [Day]] = [:]

    public init(directory: URL? = nil) {
        let base = directory
            ?? FileManager.default.containerURL(forSecurityApplicationGroupIdentifier: Store.appGroup)
            ?? FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask)[0]
        dir = base.appendingPathComponent("3ibada", isDirectory: true)
        try? FileManager.default.createDirectory(at: dir.appendingPathComponent("cache"), withIntermediateDirectories: true)
    }

    // MARK: settings

    public func loadSettings() -> Settings {
        guard let data = try? Data(contentsOf: dir.appendingPathComponent("settings.json")),
              let s = try? JSONDecoder().decode(Settings.self, from: data) else { return Settings() }
        return s
    }

    public func save(_ s: Settings) {
        if let data = try? JSONEncoder().encode(s) { try? data.write(to: dir.appendingPathComponent("settings.json"), options: .atomic) }
    }

    // MARK: schedule

    public static func cacheKey(_ loc: Location, _ y: Int, _ m: Int) -> String {
        if loc.morocco { return String(format: "ma_habous_%d_%04d_%02d", loc.code, y, m) }
        return String(format: "global_%.3f_%.3f_m%d_s%d_%04d_%02d", loc.lat, loc.lon, loc.method.apiId, loc.asrHanafi ? 1 : 0, y, m)
            .replacingOccurrences(of: "-", with: "n").replacingOccurrences(of: ".", with: "_")
    }

    private func file(_ name: String) -> URL { dir.appendingPathComponent("cache").appendingPathComponent(name) }

    /// Cached base days (no offsets), or nil. Never touches the network.
    public func cached(_ loc: Location, _ y: Int, _ m: Int) -> [Day]? {
        let key = Store.cacheKey(loc, y, m)
        lock.lock(); defer { lock.unlock() }
        if let v = memory[key] { return v }
        guard let data = try? Data(contentsOf: file("\(key).json")),
              let days = try? JSONDecoder().decode([Day].self, from: data), !days.isEmpty else { return nil }
        memory[key] = days
        return days
    }

    /// Month with offsets applied: cache if present, otherwise the offline engine.
    public func month(_ loc: Location, _ y: Int, _ m: Int) -> [Day] {
        let base = cached(loc, y, m) ?? Store.offline(loc, y, m)
        return base.map { $0.withOffsets(loc.offsets) }
    }

    public func day(_ loc: Location, _ date: YMD) -> Day {
        month(loc, date.y, date.m).first { $0.date == date } ?? Astro.day(date, loc)
    }

    public static func offline(_ loc: Location, _ y: Int, _ m: Int) -> [Day] {
        var zero = loc; zero.offsets = [0, 0, 0, 0, 0, 0]
        return (1...YMD.daysInMonth(y, m)).map { Astro.day(YMD(y, m, $0), zero) }
    }

    /// Download a month if it is not cached. Returns true when new data was stored.
    @discardableResult
    public func fetch(_ loc: Location, _ y: Int, _ m: Int, session: URLSession = .shared) async -> Bool {
        if cached(loc, y, m) != nil { return false }
        var days: [Day] = []
        if loc.morocco, let res = try? await session.data(from: Habous.monthURL(y, m)), let js = String(data: res.0, encoding: .utf8) {
            let hijri = (try? await session.data(from: Habous.hijriURL)).flatMap { String(data: $0.0, encoding: .utf8) }
            days = Habous.parseMonth(js, code: loc.code, hijriJS: hijri)
        }
        if days.isEmpty, let res = try? await session.data(from: AlAdhan.calendarURL(loc, y, m)),
           (res.1 as? HTTPURLResponse)?.statusCode == 200 {
            days = AlAdhan.parse(res.0)
        }
        guard !days.isEmpty else { return false }
        let key = Store.cacheKey(loc, y, m)
        if let data = try? JSONEncoder().encode(days) { try? data.write(to: file("\(key).json"), options: .atomic) }
        lock.lock(); memory[key] = days; lock.unlock()
        return true
    }
}

/// Next-prayer state.
public struct Snapshot: Sendable {
    public var current: Prayer, next: Prayer
    public var nextMinute: Int
    public var nextDate: Date
    public var previousDate: Date
    public func remaining(_ now: Date = Date()) -> TimeInterval { max(0, nextDate.timeIntervalSince(now)) }
    public func progress(_ now: Date = Date()) -> Double {
        let w = max(1, nextDate.timeIntervalSince(previousDate))
        return min(1, max(0, now.timeIntervalSince(previousDate) / w))
    }

    public static func evaluate(now: Date, today: Day, tomorrow: Day, tz: TimeZone = .current) -> Snapshot {
        var prev = today.date.adding(-1).instant(minute: today.time(.isha), tz: tz)
        var current = Prayer.isha
        for p in Prayer.obligatory {
            let at = today.date.instant(minute: today.time(p), tz: tz)
            if at > now { return Snapshot(current: current, next: p, nextMinute: today.time(p), nextDate: at, previousDate: prev) }
            prev = at; current = p
        }
        let fajr = tomorrow.date.instant(minute: tomorrow.time(.fajr), tz: tz)
        return Snapshot(current: .isha, next: .fajr, nextMinute: tomorrow.time(.fajr), nextDate: fajr, previousDate: prev)
    }
}

/// Accent-insensitive Arabic / French / English city search.
public enum Catalog {
    public static func norm(_ s: String) -> String {
        let folded = s.trimmingCharacters(in: .whitespaces).folding(options: [.diacriticInsensitive, .caseInsensitive], locale: nil)
        var out = ""
        for ch in folded {
            switch ch {
            case "أ", "إ", "آ", "ٱ": out.append("ا")
            case "ة": out.append("ه")
            case "ى", "ئ": out.append("ي")
            case "ؤ": out.append("و")
            case "-", "'", "’", " ", "_": continue
            default: out.append(ch)
            }
        }
        return out
    }

    public static func search(_ q: String) -> [City] {
        let n = norm(q)
        if n.isEmpty { return cities }
        return cities.compactMap { c -> (Int, City)? in
            let ar = norm(c.ar), la = norm(c.name), re = norm(c.region)
            if la == n || ar == n { return (0, c) }
            if la.hasPrefix(n) || ar.hasPrefix(n) { return (1, c) }
            if la.contains(n) || ar.contains(n) { return (2, c) }
            if re.contains(n) { return (3, c) }
            return nil
        }.sorted { ($0.0, $0.1.code) < ($1.0, $1.1.code) }.map(\.1)
    }

    public static func location(_ c: City, keeping old: Location) -> Location {
        var l = Location()
        l.morocco = true; l.code = c.code; l.name = c.name; l.nameAr = c.ar; l.country = "Morocco"
        l.lat = c.lat; l.lon = c.lon; l.method = .moroccoHabous; l.tzId = "Africa/Casablanca"
        l.asrHanafi = old.asrHanafi; l.offsets = old.offsets
        return l
    }

    public static func location(_ w: World, keeping old: Location) -> Location {
        var l = Location()
        l.morocco = false; l.code = 0; l.name = w.name; l.nameAr = w.ar; l.country = w.country
        l.lat = w.lat; l.lon = w.lon; l.utcMin = w.utcMin; l.method = w.method
        l.asrHanafi = old.asrHanafi; l.offsets = old.offsets
        return l
    }

    /// Nearest official Moroccan city, for "use my location" inside Morocco.
    public static func nearest(lat: Double, lon: Double) -> (City, Double) {
        func km(_ c: City) -> Double {
            let p1 = lat * .pi / 180, p2 = c.lat * .pi / 180, dp = p2 - p1, dl = (c.lon - lon) * .pi / 180
            let a = pow(sin(dp / 2), 2) + cos(p1) * cos(p2) * pow(sin(dl / 2), 2)
            return 6371 * 2 * atan2(sqrt(a), sqrt(1 - a))
        }
        let best = cities.min { km($0) < km($1) }!
        return (best, km(best))
    }
}

public extension Location {
    /// The place's own time zone: times are shown and counted down in it.
    var timeZone: TimeZone {
        if morocco { return TimeZone(identifier: "Africa/Casablanca") ?? .current }
        if let id = tzId, let tz = TimeZone(identifier: id) { return tz }
        if let m = utcMin, let tz = TimeZone(secondsFromGMT: m * 60) { return tz }
        return .current
    }
}

/// Today and tomorrow for the stored settings: what the app, widgets and notifications all read.
public struct DayPair: Sendable {
    public var today: Day, tomorrow: Day
    public static func load(_ s: Settings, store: Store = .shared, now: Date = Date()) -> DayPair {
        let d = YMD.today(in: s.location.timeZone, now: now)
        return DayPair(today: store.day(s.location, d), tomorrow: store.day(s.location, d.adding(1)))
    }
    public func snapshot(_ s: Settings, now: Date = Date()) -> Snapshot {
        Snapshot.evaluate(now: now, today: today, tomorrow: tomorrow, tz: s.location.timeZone)
    }
}
