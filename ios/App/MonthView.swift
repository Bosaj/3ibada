import SwiftUI
import IbadaKit

struct MonthView: View {
    @EnvironmentObject var model: AppModel
    @State private var offset = 0

    private var ym: (Int, Int) {
        let d = YMD.today(in: model.settings.location.timeZone)
        let n = d.y * 12 + (d.m - 1) + offset
        return (n / 12, n % 12 + 1)
    }

    var body: some View {
        let (y, m) = ym
        let days = model.store.month(model.settings.location, y, m)
        let today = YMD.today(in: model.settings.location.timeZone)
        NavigationStack {
            List {
                ForEach(days, id: \.date) { d in
                    row(d, isToday: d.date == today)
                        .listRowBackground(d.date == today ? Palette.panel : Palette.page)
                }
            }
            .listStyle(.plain)
            .navigationTitle(monthTitle(y, m))
            .toolbar {
                ToolbarItemGroup(placement: .topBarTrailing) {
                    Button { offset -= 1 } label: { Image(systemName: "chevron.backward") }
                    Button { offset += 1 } label: { Image(systemName: "chevron.forward") }
                }
            }
            .task(id: offset) { _ = await model.store.fetch(model.settings.location, y, m) }
        }
    }

    private func monthTitle(_ y: Int, _ m: Int) -> String {
        let f = DateFormatter()
        f.locale = Locale(identifier: model.lang == .ar ? "ar_MA" : model.lang == .fr ? "fr_FR" : "en_US")
        return "\(f.standaloneMonthSymbols[m - 1].capitalized) \(y)"
    }

    private func row(_ d: Day, isToday: Bool) -> some View {
        VStack(alignment: .leading, spacing: 6) {
            HStack {
                if isToday { Rectangle().fill(Palette.saffron).frame(width: 3, height: 16) }
                Text("\(d.date.d)").font(.board(18, .bold))
                    .foregroundStyle(d.date.weekday == 4 ? Palette.accent : Palette.ink)
                if let e = Ev.on(d.hijri) {
                    Circle().fill(Palette.saffron).frame(width: 6, height: 6)
                    Text(e.name(model.lang)).font(.footnote.weight(.semibold))
                } else {
                    Text("\(d.hijri.day) \(d.hijri.monthName(model.lang))").font(.footnote).foregroundStyle(Palette.muted)
                }
                Spacer()
            }
            HStack(spacing: 0) {
                ForEach(Prayer.allCases, id: \.self) { p in
                    Text(model.hm(d.time(p))).font(.board(14, .medium))
                        .foregroundStyle(p == .chorouq ? Palette.muted : Palette.ink)
                        .frame(maxWidth: .infinity)
                }
            }
        }
        .padding(.vertical, 4)
    }
}
