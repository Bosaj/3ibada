import SwiftUI
import IbadaKit
import WidgetKit

@main
struct IbadaApp: App {
    @StateObject private var model = AppModel()
    @Environment(\.scenePhase) private var phase

    var body: some Scene {
        WindowGroup {
            RootView()
                .environmentObject(model)
                .environment(\.layoutDirection, model.settings.lang.isRTL ? .rightToLeft : .leftToRight)
                .task { await model.refresh() }
                .onChange(of: phase) { _, p in if p == .active { Task { await model.refresh() } } }
        }
    }
}

@MainActor
final class AppModel: ObservableObject {
    let store = Store.shared
    @Published var settings: Settings {
        didSet {
            guard settings != oldValue else { return }
            store.save(settings)
            reload()
            if settings.location != oldValue.location { Task { await refresh() } } else { afterChange() }
        }
    }
    @Published private(set) var days: DayPair
    @Published private(set) var syncing = false

    init() {
        let s = Store.shared.loadSettings()
        settings = s
        days = DayPair.load(s)
    }

    var lang: Lang { settings.lang }
    func t(_ k: Strings.K) -> String { Strings.t(k, lang) }
    func hm(_ minute: Int) -> String { formatHM(minute, hour24: settings.hour24) }

    func reload() { days = DayPair.load(settings) }

    /// Fetch this month (and next month near its end), then refresh widgets and notifications.
    func refresh() async {
        syncing = true
        let loc = settings.location
        let d = YMD.today(in: loc.timeZone)
        _ = await store.fetch(loc, d.y, d.m)
        let n = d.adding(7)
        if (n.y, n.m) != (d.y, d.m) { _ = await store.fetch(loc, n.y, n.m) }
        reload()
        syncing = false
        afterChange()
    }

    private func afterChange() {
        WidgetCenter.shared.reloadAllTimelines()
        Task { await Notifier.schedule(settings: settings, store: store) }
    }
}

struct RootView: View {
    @EnvironmentObject var model: AppModel
    var body: some View {
        TabView {
            TodayView().tabItem { Label(model.t(.today), systemImage: "clock") }
            MonthView().tabItem { Label(model.t(.month), systemImage: "calendar") }
            QiblaView().tabItem { Label(model.t(.qibla), systemImage: "location.north.line") }
            PlaceView().tabItem { Label(model.t(.place), systemImage: "mappin.and.ellipse") }
            SettingsView().tabItem { Label(model.t(.settings), systemImage: "slider.horizontal.3") }
        }
        .tint(Palette.accent)
    }
}
