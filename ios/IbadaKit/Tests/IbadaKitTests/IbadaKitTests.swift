import XCTest
@testable import IbadaKit

/// Mirrors the Rust tests in `native/src`, so both apps agree on the same inputs.
final class IbadaKitTests: XCTestCase {
    func testDayArithmetic() {
        for z in [-1000, 0, 19000, 20788, 60000] { XCTAssertEqual(YMD(days: z).days, z) }
        XCTAssertEqual(YMD(1970, 1, 1).days, 0)
        XCTAssertEqual(YMD(2026, 11, 30).adding(1), YMD(2026, 12, 1))
        XCTAssertEqual(YMD(2026, 11, 30).weekday, 0) // Monday
    }

    func testParseHM() {
        XCTAssertEqual(parseHM("05:42 (+00)"), 342)
        XCTAssertEqual(parseHM("5:07"), 307)
        XCTAssertEqual(formatHM(13 * 60 + 5, hour24: true), "13:05")
    }

    func testHabousParser() {
        let js = #"var data = {"annee":2026,"mois":11,"villes":[{"c":58,"h":[["05:56","07:21","12:36","15:23","17:49","19:14"],["05:57","07:22","12:36","15:22","17:48","19:13"]]}]};"#
        let days = Habous.parseMonth(js, code: 58)
        XCTAssertEqual(days.count, 2)
        XCTAssertEqual(days[0].t[0], 5 * 60 + 56)
        XCTAssertEqual(days[0].source, .habous)
        XCTAssertTrue(Habous.parseMonth(js, code: 999).isEmpty)
    }

    func testMoonSighting() {
        let ann = Habous.parseAnnouncements("var h=[{debut:'2026-12-12', mois:6, annee:1448, duree:null}];")
        XCTAssertEqual(ann.count, 1)
        let d30 = Habous.resolve(YMD(2027, 1, 10), ann)
        XCTAssertEqual(d30?.day, 30)
        XCTAssertEqual(d30?.uncertain, true)
    }

    func testAstroSanity() {
        var loc = Location(); loc.tzId = nil
        let d = Astro.day(YMD(2026, 6, 21), loc)
        for i in 0..<5 { XCTAssertLessThan(d.t[i], d.t[i + 1]) }
        var makkah = Location()
        makkah.morocco = false; makkah.lat = 21.4225; makkah.lon = 39.8262; makkah.utcMin = 180; makkah.method = .ummAlQura
        let m = Astro.day(YMD(2026, 1, 10), makkah)
        XCTAssertEqual(m.time(.isha) - m.time(.maghrib), 90)
    }

    func testQibla() {
        let q = Qibla.compute(lat: 34.0209, lon: -6.8416)
        XCTAssertEqual(q.bearing, 95, accuracy: 3)
    }

    func testCatalog() {
        XCTAssertEqual(cities.count, 190)
        XCTAssertEqual(Set(cities.map(\.code)).count, 190)
        XCTAssertEqual(Catalog.search("rabat").first?.code, 1)
        XCTAssertEqual(Catalog.search("الرباط").first?.code, 1)
        XCTAssertEqual(Catalog.search("Tétouan").first?.code, 15)
    }

    func testEventsAndReminders() {
        XCTAssertEqual(Ev.on(Hijri(day: 1, month: 10, year: 1448)), .eidFitr)
        XCTAssertNil(Ev.on(Hijri(day: 14, month: 9, year: 1448)))
        let s = Settings()
        let t = [300, 400, 760, 930, 1050, 1140]
        let fri = Day(date: YMD(2026, 12, 18), t: t, hijri: Hijri(day: 27, month: 6, year: 1448), source: .offline)
        let sat = Day(date: YMD(2026, 12, 19), t: t, hijri: Hijri(day: 28, month: 6, year: 1448), source: .offline)
        let alerts = Reminders.forDay(fri, tomorrow: sat, s)
        XCTAssertTrue(alerts.contains { $0.id.hasSuffix("kahf") && $0.minute == 540 })
        XCTAssertTrue(alerts.contains { $0.id.hasSuffix("jumua") && $0.minute == 760 - 45 })
        XCTAssertFalse(alerts.contains { $0.id.hasSuffix("r2") })
    }

    func testSnapshot() {
        let t = [300, 420, 780, 990, 1140, 1230]
        let today = Day(date: YMD(2026, 11, 30), t: t, hijri: Hijri(day: 1, month: 1, year: 1448), source: .offline)
        let tomorrow = Day(date: YMD(2026, 12, 1), t: t, hijri: Hijri(day: 2, month: 1, year: 1448), source: .offline)
        let utc = TimeZone(identifier: "UTC")!
        let now = today.date.instant(minute: 14 * 60, tz: utc)
        let s = Snapshot.evaluate(now: now, today: today, tomorrow: tomorrow, tz: utc)
        XCTAssertEqual(s.next, .asr)
        XCTAssertEqual(s.remaining(now), 2.5 * 3600, accuracy: 1)
    }
}
