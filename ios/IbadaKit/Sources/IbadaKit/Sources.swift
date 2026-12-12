import Foundation

/// Parser for the Ministry of Habous timetable (`horaires-YYYY-MM.js`) and moon-sighting file (`hijri.js`).
public enum Habous {
    public static let base = "https://www.habous.gov.ma/data"
    public static func monthURL(_ y: Int, _ m: Int) -> URL { URL(string: String(format: "%@/horaires-%04d-%02d.js", base, y, m))! }
    public static let hijriURL = URL(string: "\(base)/hijri.js")!

    public struct Announcement: Equatable, Sendable { public var start: YMD; public var month: Int; public var year: Int; public var duration: Int? }

    static func int(_ v: Any?) -> Int? {
        if let i = v as? Int { return i }
        if let s = v as? String { return Int(s.trimmingCharacters(in: .whitespaces)) }
        if let d = v as? Double { return Int(d) }
        return nil
    }

    public static func parseMonth(_ js: String, code rawCode: Int, hijriJS: String? = nil) -> [Day] {
        let code = rawCode == 303 ? 94 : rawCode
        guard let a = js.firstIndex(of: "{"), let b = js.lastIndex(of: "}"), a < b,
              let data = String(js[a...b]).data(using: .utf8),
              let root = try? JSONSerialization.jsonObject(with: data) as? [String: Any],
              let year = int(root["annee"]), let month = int(root["mois"]),
              let villes = root["villes"] as? [[String: Any]] else { return [] }
        let ann = hijriJS.map(parseAnnouncements) ?? []
        guard let ville = villes.first(where: { int($0["c"]) == code }), let rows = ville["h"] as? [[Any]] else { return [] }
        let dim = YMD.daysInMonth(year, month)
        var out: [Day] = []
        for (i, row) in rows.prefix(dim).enumerated() where row.count >= 6 {
            let date = YMD(year, month, i + 1)
            let t = (0..<6).map { parseHM(row[$0] as? String ?? "") ?? 0 }
            out.append(Day(date: date, t: t, hijri: resolve(date, ann) ?? HijriCalendar.fromGregorian(date, adjust: -1), source: .habous))
        }
        return out
    }

    public static func parseAnnouncements(_ js: String) -> [Announcement] {
        let pattern = #"debut\s*:\s*['"](\d{4})-(\d{2})-(\d{2})['"]\s*,\s*mois\s*:\s*(\d+)\s*,\s*annee\s*:\s*(\d+)\s*,\s*duree\s*:\s*(null|\d+)"#
        guard let re = try? NSRegularExpression(pattern: pattern) else { return [] }
        let ns = js as NSString
        return re.matches(in: js, range: NSRange(location: 0, length: ns.length)).compactMap { m in
            func g(_ i: Int) -> String { ns.substring(with: m.range(at: i)) }
            guard let y = Int(g(1)), let mo = Int(g(2)), let d = Int(g(3)), let hm = Int(g(4)), let hy = Int(g(5)) else { return nil }
            return Announcement(start: YMD(y, mo, d), month: hm, year: hy, duration: Int(g(6)))
        }
    }

    public static func resolve(_ date: YMD, _ list: [Announcement]) -> Hijri? {
        for e in list.reversed() {
            let offset = date.days - e.start.days + 1
            if offset < 1 { continue }
            if offset > (e.duration ?? 30) { return nil }
            return Hijri(day: offset, month: e.month, year: e.year, uncertain: e.duration == nil && offset == 30)
        }
        return nil
    }
}

/// AlAdhan monthly calendar.
public enum AlAdhan {
    public static func calendarURL(_ loc: Location, _ y: Int, _ m: Int) -> URL {
        URL(string: String(format: "https://api.aladhan.com/v1/calendar/%d/%d?latitude=%.4f&longitude=%.4f&method=%d&school=%d",
                           y, m, loc.lat, loc.lon, loc.method.apiId, loc.asrHanafi ? 1 : 0))!
    }

    public static func parse(_ data: Data) -> [Day] {
        guard let root = try? JSONSerialization.jsonObject(with: data) as? [String: Any],
              let items = root["data"] as? [[String: Any]] else { return [] }
        return items.compactMap { item in
            guard let timings = item["timings"] as? [String: String], let date = item["date"] as? [String: Any],
                  let g = date["gregorian"] as? [String: Any], let h = date["hijri"] as? [String: Any],
                  let d = Habous.int(g["day"]), let m = Habous.int((g["month"] as? [String: Any])?["number"]), let y = Habous.int(g["year"]) else { return nil }
            let t = ["Fajr", "Sunrise", "Dhuhr", "Asr", "Maghrib", "Isha"].map { parseHM(timings[$0] ?? "") ?? 0 }
            let hijri = Hijri(day: Habous.int(h["day"]) ?? 1, month: Habous.int((h["month"] as? [String: Any])?["number"]) ?? 1, year: Habous.int(h["year"]) ?? 1448)
            return Day(date: YMD(y, m, d), t: t, hijri: hijri, source: .alAdhan)
        }
    }
}
