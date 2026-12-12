import SwiftUI
import CoreLocation
import IbadaKit

/// One-shot location for "Use my location".
@MainActor
final class Locator: NSObject, ObservableObject, CLLocationManagerDelegate {
    private let manager = CLLocationManager()
    private var continuation: CheckedContinuation<CLLocation?, Never>?
    override init() { super.init(); manager.delegate = self; manager.desiredAccuracy = kCLLocationAccuracyKilometer }

    func current() async -> CLLocation? {
        manager.requestWhenInUseAuthorization()
        return await withCheckedContinuation { c in continuation = c; manager.requestLocation() }
    }
    nonisolated func locationManager(_ m: CLLocationManager, didUpdateLocations l: [CLLocation]) {
        Task { @MainActor in continuation?.resume(returning: l.last); continuation = nil }
    }
    nonisolated func locationManager(_ m: CLLocationManager, didFailWithError e: Error) {
        Task { @MainActor in continuation?.resume(returning: nil); continuation = nil }
    }
}

struct PlaceView: View {
    @EnvironmentObject var model: AppModel
    @StateObject private var locator = Locator()
    @State private var query = ""
    @State private var found: [Location] = []
    @State private var busy = false

    var body: some View {
        let current = model.settings.location
        NavigationStack {
            List {
                Section {
                    Button { Task { await useMyLocation() } } label: {
                        Label(model.t(.useLocation), systemImage: "location.fill")
                    }
                    .disabled(busy)
                }
                if !found.isEmpty {
                    Section(model.t(.worldwide)) {
                        ForEach(found, id: \.self) { l in placeRow(l.display(model.lang), l.country, selected: l == current) { pick(l) } }
                    }
                }
                Section(model.t(.official)) {
                    ForEach(Catalog.search(query), id: \.code) { c in
                        placeRow(model.lang == .ar ? c.ar : c.name, c.region, selected: current.morocco && current.code == c.code) {
                            pick(Catalog.location(c, keeping: current))
                        }
                    }
                }
                Section(model.t(.worldwide)) {
                    ForEach(worldPresets.filter { query.isEmpty || Catalog.norm($0.name).contains(Catalog.norm(query)) || $0.ar.contains(query) }, id: \.name) { w in
                        placeRow(model.lang == .ar ? w.ar : w.name, w.country, selected: !current.morocco && current.name == w.name) {
                            pick(Catalog.location(w, keeping: current))
                        }
                    }
                }
            }
            .navigationTitle(model.t(.place))
            .searchable(text: $query, prompt: model.t(.searchCity))
            .onSubmit(of: .search) { Task { await geocode() } }
            .overlay { if busy { ProgressView() } }
        }
    }

    private func placeRow(_ title: String, _ subtitle: String, selected: Bool, action: @escaping () -> Void) -> some View {
        Button(action: action) {
            HStack {
                Rectangle().fill(selected ? Palette.saffron : .clear).frame(width: 3, height: 28)
                Text(title).foregroundStyle(Palette.ink)
                Spacer()
                Text(subtitle).font(.caption).foregroundStyle(Palette.muted)
            }
        }
    }

    private func pick(_ l: Location) {
        var s = model.settings
        s.location = l
        model.settings = s
    }

    /// Location from a placemark; inside Morocco, the nearest official Habous city.
    private func location(from p: CLPlacemark) -> Location? {
        guard let c = p.location?.coordinate else { return nil }
        if p.isoCountryCode == "MA" { return Catalog.location(Catalog.nearest(lat: c.latitude, lon: c.longitude).0, keeping: model.settings.location) }
        var l = Location()
        l.morocco = false; l.code = 0
        l.name = p.locality ?? p.name ?? "—"; l.nameAr = l.name
        l.country = p.country ?? ""
        l.lat = c.latitude; l.lon = c.longitude
        l.tzId = p.timeZone?.identifier
        l.method = Method.forCountry(p.isoCountryCode ?? "")
        l.asrHanafi = model.settings.location.asrHanafi
        l.offsets = model.settings.location.offsets
        return l
    }

    private func useMyLocation() async {
        busy = true; defer { busy = false }
        guard let here = await locator.current(),
              let p = try? await CLGeocoder().reverseGeocodeLocation(here).first,
              let l = location(from: p) else { return }
        pick(l)
    }

    private func geocode() async {
        guard query.trimmingCharacters(in: .whitespaces).count >= 2 else { return }
        busy = true; defer { busy = false }
        let marks = (try? await CLGeocoder().geocodeAddressString(query)) ?? []
        found = marks.compactMap(location(from:))
    }
}
