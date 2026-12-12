import SwiftUI
import IbadaKit

struct TodayView: View {
    @EnvironmentObject var model: AppModel

    var body: some View {
        TimelineView(.periodic(from: .now, by: 1)) { ctx in
            let s = model.settings
            let d = model.days
            let snap = d.snapshot(s, now: ctx.date)
            ScrollView {
                VStack(alignment: .leading, spacing: 24) {
                    header(d.today)
                    hero(snap, now: ctx.date)
                    ramadanStrip(d.today)
                    ledger(d.today, snap: snap, now: ctx.date)
                    nextEvent(d.today)
                    footer(d.today)
                }
                .padding(20)
            }
            .background(Palette.page)
            .refreshable { await model.refresh() }
        }
    }

    private func header(_ today: Day) -> some View {
        HStack(alignment: .firstTextBaseline) {
            VStack(alignment: .leading, spacing: 2) {
                Text(model.settings.location.display(model.lang)).font(.headline)
                Text(today.hijri.format(model.lang)).font(.subheadline).foregroundStyle(Palette.muted)
            }
            Spacer()
            Image(systemName: "seal.fill").foregroundStyle(Palette.saffron).accessibilityHidden(true)
        }
        .foregroundStyle(Palette.ink)
    }

    private func hero(_ snap: Snapshot, now: Date) -> some View {
        VStack(alignment: .leading, spacing: 6) {
            Kicker(text: model.t(.next))
            Text(Strings.prayer(snap.next, model.lang)).font(.system(size: 56, weight: .bold).width(.condensed))
            HStack(alignment: .firstTextBaseline) {
                Text(model.hm(snap.nextMinute)).font(.board(40, .light)).foregroundStyle(Palette.accent)
                Spacer()
                Text(timerInterval: min(now, snap.nextDate)...snap.nextDate, countsDown: true).font(.board(28, .medium)).multilineTextAlignment(.trailing)
            }
            ProgressView(value: snap.progress(now)).tint(Palette.accent)
            Text(Strings.remaining(snap.remaining(now), model.lang)).font(.footnote).foregroundStyle(Palette.muted)
        }
        .foregroundStyle(Palette.ink)
        .accessibilityElement(children: .combine)
    }

    @ViewBuilder private func ramadanStrip(_ today: Day) -> some View {
        if model.settings.ramadanMode, today.hijri.month == 9 {
            VStack(alignment: .leading, spacing: 8) {
                Kicker(text: "\(model.t(.ramadan)) · \(model.t(.day)) \(today.hijri.day)", color: Palette.saffron)
                HStack {
                    stat(model.t(.imsak), model.hm(Reminders.imsak(today, model.settings)), Palette.ink)
                    Spacer()
                    stat(model.t(.iftar), model.hm(today.time(.maghrib)), Palette.accent)
                }
            }
            .padding(16)
            .background(Palette.panel)
            .overlay(Rectangle().stroke(Palette.rule))
        }
    }

    private func stat(_ label: String, _ value: String, _ color: Color) -> some View {
        VStack(alignment: .leading) {
            Text(label).font(.footnote).foregroundStyle(Palette.muted)
            Text(value).font(.board(28)).foregroundStyle(color)
        }
    }

    private func ledger(_ today: Day, snap: Snapshot, now: Date) -> some View {
        let nowMin = Calendar.current.dateComponents(in: model.settings.location.timeZone, from: now)
        let minute = (nowMin.hour ?? 0) * 60 + (nowMin.minute ?? 0)
        return VStack(spacing: 0) {
            Rectangle().fill(Palette.ink).frame(height: 1)
            ForEach(Prayer.allCases, id: \.self) { p in
                let t = today.time(p)
                let isNext = snap.next == p && snap.nextMinute == t
                LedgerRow(name: Strings.prayer(p, model.lang), time: model.hm(t), isNext: isNext,
                          dimmed: p == .chorouq || (!isNext && t <= minute))
            }
        }
        .background(Palette.panel)
    }

    @ViewBuilder private func nextEvent(_ today: Day) -> some View {
        if let next = Ev.next(after: today) {
            let (e, n) = next
            HStack {
                VStack(alignment: .leading, spacing: 4) {
                    Kicker(text: model.t(.nextEvent))
                    Text(e.name(model.lang)).font(.title3.weight(.semibold)).foregroundStyle(Palette.ink)
                }
                Spacer()
                Text(n == 0 ? model.t(.todayWord) : n == 1 ? model.t(.tomorrow) : "\(model.t(.inWord)) \(n) \(model.t(.days))")
                    .font(.subheadline.weight(.medium)).foregroundStyle(Palette.accent)
            }
        }
    }

    private func footer(_ today: Day) -> some View {
        let src: Strings.K = today.source == .habous ? .sourceHabous : today.source == .alAdhan ? .sourceAlAdhan : .sourceOffline
        return HStack {
            Text(model.t(src))
            if model.syncing { ProgressView().controlSize(.mini) }
        }
        .font(.caption).foregroundStyle(Palette.muted)
    }
}
