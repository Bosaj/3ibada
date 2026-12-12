import WidgetKit
import SwiftUI
import IbadaKit

/// Home screen and Lock Screen widgets. The timeline has one entry per prayer change;
/// the countdown itself is a live `Text(timerInterval:)`, so no refresh is spent on it.
struct Entry: TimelineEntry {
    let date: Date
    let settings: Settings
    let days: DayPair
    let snap: Snapshot
}

struct Provider: TimelineProvider {
    func entry(at date: Date) -> Entry {
        let s = Store.shared.loadSettings()
        let days = DayPair.load(s, now: date)
        return Entry(date: date, settings: s, days: days, snap: days.snapshot(s, now: date))
    }

    func placeholder(in context: Context) -> Entry { entry(at: Date()) }
    func getSnapshot(in context: Context, completion: @escaping (Entry) -> Void) { completion(entry(at: Date())) }

    func getTimeline(in context: Context, completion: @escaping (Timeline<Entry>) -> Void) {
        var entries = [entry(at: Date())]
        // Next six prayer changes (about a day), each a fresh entry.
        for _ in 0..<6 {
            let next = entries.last!.snap.nextDate.addingTimeInterval(1)
            entries.append(entry(at: next))
        }
        completion(Timeline(entries: entries, policy: .atEnd))
    }
}

private enum W {
    static let saffron = Color(red: 0.95, green: 0.71, blue: 0.20)
    static let accent = Color(red: 0.56, green: 0.61, blue: 1.0)
}

struct IbadaWidgetView: View {
    @Environment(\.widgetFamily) var family
    let e: Entry

    var lang: Lang { e.settings.lang }
    func hm(_ m: Int) -> String { formatHM(m, hour24: e.settings.hour24) }
    var name: String { Strings.prayer(e.snap.next, lang) }

    var body: some View {
        content
            .environment(\.layoutDirection, lang.isRTL ? .rightToLeft : .leftToRight)
            .containerBackground(for: .widget) { Color(red: 0.055, green: 0.059, blue: 0.071) }
    }

    @ViewBuilder var content: some View {
        switch family {
        case .accessoryInline:
            Text("\(name) \(hm(e.snap.nextMinute))")
        case .accessoryCircular:
            Gauge(value: e.snap.progress(e.date)) {
                Text(String(name.prefix(1)))
            } currentValueLabel: {
                Text(hm(e.snap.nextMinute)).font(.system(size: 11, weight: .semibold).width(.condensed))
            }
            .gaugeStyle(.accessoryCircular)
        case .accessoryRectangular:
            VStack(alignment: .leading, spacing: 1) {
                HStack {
                    Text(name).font(.headline)
                    Spacer()
                    Text(hm(e.snap.nextMinute)).font(.headline.width(.condensed).monospacedDigit())
                }
                Text(timerInterval: e.date...e.snap.nextDate, countsDown: true).font(.body.monospacedDigit())
                Text(e.days.today.hijri.format(lang)).font(.caption2).lineLimit(1)
            }
        case .systemMedium:
            HStack(alignment: .top, spacing: 16) {
                hero
                VStack(spacing: 3) {
                    ForEach(Prayer.allCases, id: \.self) { p in
                        HStack {
                            Rectangle().fill(p == e.snap.next ? W.saffron : .clear).frame(width: 2)
                            Text(Strings.prayer(p, lang)).font(.caption.weight(p == e.snap.next ? .bold : .regular))
                            Spacer()
                            Text(hm(e.days.today.time(p))).font(.caption.width(.condensed).monospacedDigit())
                        }
                        .foregroundStyle(p == .chorouq ? .secondary : .primary)
                    }
                }
            }
            .foregroundStyle(.white)
        default:
            hero.foregroundStyle(.white)
        }
    }

    var hero: some View {
        VStack(alignment: .leading, spacing: 4) {
            Text(e.settings.location.display(lang)).font(.caption2).foregroundStyle(.secondary)
            Text(name).font(.system(size: 26, weight: .bold).width(.condensed))
            Text(hm(e.snap.nextMinute)).font(.system(size: 22, weight: .light).width(.condensed).monospacedDigit()).foregroundStyle(W.accent)
            Text(timerInterval: e.date...e.snap.nextDate, countsDown: true).font(.callout.monospacedDigit())
            Spacer(minLength: 0)
            Rectangle().fill(W.saffron).frame(height: 2).frame(maxWidth: .infinity, alignment: .leading)
                .scaleEffect(x: e.snap.progress(e.date), y: 1, anchor: .leading)
        }
    }
}

struct PrayerWidget: Widget {
    var body: some WidgetConfiguration {
        StaticConfiguration(kind: "IbadaPrayer", provider: Provider()) { IbadaWidgetView(e: $0) }
            .configurationDisplayName("3ibada")
            .description("Next prayer and countdown")
            .supportedFamilies([.systemSmall, .systemMedium, .accessoryRectangular, .accessoryCircular, .accessoryInline])
    }
}

@main
struct IbadaWidgets: WidgetBundle {
    var body: some Widget { PrayerWidget() }
}
