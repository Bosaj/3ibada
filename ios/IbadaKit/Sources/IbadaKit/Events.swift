import Foundation

/// Islamic calendar events and extra reminders (same rules as `native/src/events.rs`).
public enum Ev: String, CaseIterable, Sendable {
    case newYear, ashura, mawlid, israMiraj, midShaban, ramadanStart, laylatQadr, eidFitr, arafah, eidAdha, whiteDay

    public static func on(_ h: Hijri) -> Ev? {
        switch (h.month, h.day) {
        case (1, 1): return .newYear
        case (1, 10): return .ashura
        case (3, 12): return .mawlid
        case (7, 27): return .israMiraj
        case (8, 15): return .midShaban
        case (9, 1): return .ramadanStart
        case (9, 27): return .laylatQadr
        case (10, 1): return .eidFitr
        case (12, 9): return .arafah
        case (12, 10): return .eidAdha
        case (12, 13): return nil // days of Tashriq: no fast
        case (let m, 13...15) where m != 9: return .whiteDay
        default: return nil
        }
    }

    public func name(_ l: Lang) -> String {
        switch (self, l) {
        case (.newYear, .ar): "رأس السنة الهجرية"
        case (.newYear, .fr): "Nouvel an hégirien"
        case (.newYear, .en): "Islamic New Year"
        case (.ashura, .ar): "عاشوراء"
        case (.ashura, _): "Ashura"
        case (.mawlid, .ar): "المولد النبوي"
        case (.mawlid, .fr): "Mawlid (naissance du Prophète)"
        case (.mawlid, .en): "Mawlid an-Nabi"
        case (.israMiraj, .ar): "الإسراء والمعراج"
        case (.israMiraj, .fr): "Isra et Mi'raj"
        case (.israMiraj, .en): "Isra and Mi'raj"
        case (.midShaban, .ar): "ليلة النصف من شعبان"
        case (.midShaban, .fr): "Mi-Cha'bane"
        case (.midShaban, .en): "Mid-Sha'ban"
        case (.ramadanStart, .ar): "أول رمضان"
        case (.ramadanStart, .fr): "Début du Ramadan"
        case (.ramadanStart, .en): "First of Ramadan"
        case (.laylatQadr, .ar): "ليلة القدر (27)"
        case (.laylatQadr, .fr): "Laylat al-Qadr (27)"
        case (.laylatQadr, .en): "Laylat al-Qadr (27th)"
        case (.eidFitr, .ar): "عيد الفطر"
        case (.eidFitr, .fr): "Aïd al-Fitr"
        case (.eidFitr, .en): "Eid al-Fitr"
        case (.arafah, .ar): "يوم عرفة"
        case (.arafah, .fr): "Jour d'Arafat"
        case (.arafah, .en): "Day of Arafah"
        case (.eidAdha, .ar): "عيد الأضحى"
        case (.eidAdha, .fr): "Aïd al-Adha"
        case (.eidAdha, .en): "Eid al-Adha"
        case (.whiteDay, .ar): "الأيام البيض"
        case (.whiteDay, .fr): "Jours blancs (jeûne)"
        case (.whiteDay, .en): "White Days (fast)"
        }
    }

    /// Next major event (white days left out) and days until it, aligned to the official date of `today`.
    public static func next(after today: Day) -> (Ev, Int)? {
        var adj = 0
        for a in [0, -1, 1, -2, 2] {
            let h = HijriCalendar.fromGregorian(today.date, adjust: a)
            if h.day == today.hijri.day && h.month == today.hijri.month { adj = a; break }
        }
        for n in 0...400 {
            let h = n == 0 ? today.hijri : HijriCalendar.fromGregorian(today.date.adding(n), adjust: adj)
            if let e = Ev.on(h), e != .whiteDay { return (e, n) }
        }
        return nil
    }
}

public struct Alert: Sendable, Hashable {
    public var id: String
    public var title: String
    public var body: String
    public var minute: Int
    public var date: YMD
    public var sound: Bool
}

public enum Reminders {
    public static func imsak(_ d: Day, _ s: Settings) -> Int { ((d.time(.fajr) - s.imsakMin) % 1440 + 1440) % 1440 }

    /// Every alert of `today` (prayer times, reminders, Ramadan, Friday, adhkar, event eve), time-sorted.
    public static func forDay(_ today: Day, tomorrow: Day, _ s: Settings) -> [Alert] {
        let l = s.lang, city = s.location.display(l)
        let ramadan = s.ramadanMode && today.hijri.month == 9
        let friday = today.date.weekday == 4
        var out: [Alert] = []
        func add(_ id: String, _ title: String, _ minute: Int, _ body: String, _ sound: Bool = false) {
            guard minute >= 0 && minute < 1440 else { return }
            out.append(Alert(id: "\(today.date.days)-\(id)", title: title, body: "\(body) · \(city)", minute: minute, date: today.date, sound: sound))
        }
        for p in Prayer.allCases where s.alerts[p.rawValue] {
            let t = today.time(p), name = Strings.prayer(p, l)
            let title = ramadan && p == .maghrib ? Strings.t(.iftar, l) : name
            add("p\(p.rawValue)", title, t, "\(Strings.t(.timeFor, l)) \(name)", s.adhanSound)
            let jumua = friday && s.fridayReminders && p == .dhuhr
            if s.reminderMin > 0 && p != .chorouq && !jumua {
                add("r\(p.rawValue)", name, t - s.reminderMin, "\(name) \(Strings.t(.inWord, l)) \(s.reminderMin) \(Strings.t(.minShort, l))")
            }
        }
        if ramadan {
            let fajr = today.time(.fajr), ims = imsak(today, s)
            if s.suhoorMin > 0 { add("suhoor", Strings.t(.suhoor, l), fajr - s.suhoorMin, "\(Strings.t(.imsak, l)) \(formatHM(ims, hour24: s.hour24))") }
            if s.imsakMin > 0 { add("imsak", Strings.t(.imsak, l), ims, "\(Strings.prayer(.fajr, l)) \(formatHM(fajr, hour24: s.hour24))") }
        }
        if friday && s.fridayReminders {
            add("kahf", Strings.t(.kahf, l), 9 * 60, Strings.t(.kahfSub, l))
            add("jumua", Strings.t(.jumua, l), today.time(.dhuhr) - 45, Strings.t(.jumuaSub, l))
        }
        if s.adhkarReminders {
            add("am", Strings.t(.morningAdhkar, l), today.time(.fajr) + 20, Strings.t(.adhkarSub, l))
            add("pm", Strings.t(.eveningAdhkar, l), today.time(.asr) + 20, Strings.t(.adhkarSub, l))
        }
        if s.eventReminders, let e = Ev.on(tomorrow.hijri) {
            add("eve", e.name(l), today.time(.maghrib), "\(Strings.t(.tomorrow, l)) · \(tomorrow.hijri.format(l))")
        }
        return out.sorted { $0.minute < $1.minute }
    }
}
