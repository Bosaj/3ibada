import SwiftUI
import CoreLocation
import IbadaKit

/// Live compass: the dial turns with the phone, and the saffron marker shows the Kaaba.
final class Heading: NSObject, ObservableObject, CLLocationManagerDelegate {
    @Published var degrees: Double? = nil
    private let manager = CLLocationManager()
    override init() { super.init(); manager.delegate = self; manager.headingFilter = 1 }
    func start() { if CLLocationManager.headingAvailable() { manager.startUpdatingHeading() } }
    func stop() { manager.stopUpdatingHeading() }
    func locationManager(_ m: CLLocationManager, didUpdateHeading h: CLHeading) {
        degrees = h.trueHeading >= 0 ? h.trueHeading : h.magneticHeading
    }
}

struct QiblaView: View {
    @EnvironmentObject var model: AppModel
    @StateObject private var heading = Heading()

    var body: some View {
        let loc = model.settings.location
        let q = Qibla.compute(lat: loc.lat, lon: loc.lon)
        let h = heading.degrees ?? 0
        let aligned = heading.degrees != nil && abs(angleDiff(q.bearing, h)) < 3
        VStack(spacing: 28) {
            ZStack {
                Dial()
                Rectangle().fill(Palette.accent).frame(width: 3, height: 120).offset(y: -60).rotationEffect(.degrees(q.bearing))
                Rectangle().fill(Palette.saffron).frame(width: 18, height: 18).offset(y: -132).rotationEffect(.degrees(q.bearing))
                Circle().fill(Palette.ink).frame(width: 10)
            }
            .frame(width: 300, height: 300)
            .rotationEffect(.degrees(-h))
            .animation(.easeOut(duration: 0.2), value: h)
            .overlay(alignment: .top) { Triangle().fill(aligned ? Palette.saffron : Palette.ink).frame(width: 14, height: 10).offset(y: -18) }
            .sensoryFeedback(.success, trigger: aligned) { _, new in new }

            VStack(spacing: 4) {
                Kicker(text: model.t(.bearing))
                Text(String(format: "%.1f°", q.bearing)).font(.board(56, .bold))
                Text(q.cardinal).font(.board(22)).foregroundStyle(Palette.accent)
                Text("\(Int(q.distanceKm)) km · \(loc.display(model.lang))").font(.footnote).foregroundStyle(Palette.muted)
                if heading.degrees != nil { Text(model.t(.faceKaaba)).font(.footnote).foregroundStyle(Palette.muted).padding(.top, 6) }
            }
            .foregroundStyle(Palette.ink)
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .background(Palette.page)
        .onAppear { heading.start() }
        .onDisappear { heading.stop() }
    }

    private func angleDiff(_ a: Double, _ b: Double) -> Double { (a - b + 540).truncatingRemainder(dividingBy: 360) - 180 }
}

private struct Dial: View {
    var body: some View {
        ZStack {
            Circle().stroke(Palette.ink, lineWidth: 1.5)
            Circle().inset(by: 26).stroke(Palette.rule)
            ForEach(0..<72, id: \.self) { i in
                Rectangle().fill(i % 9 == 0 ? Palette.ink : Palette.muted)
                    .frame(width: 1, height: i % 9 == 0 ? 14 : i % 3 == 0 ? 8 : 4)
                    .offset(y: -150 + (i % 9 == 0 ? 7 : i % 3 == 0 ? 4 : 2))
                    .rotationEffect(.degrees(Double(i) * 5))
            }
            ForEach(0..<4, id: \.self) { i in
                let s = ["N", "E", "S", "W"][i]
                Text(s).font(.board(14, .bold)).foregroundStyle(s == "N" ? Palette.saffron : Palette.muted)
                    .offset(y: -122).rotationEffect(.degrees(Double(i) * 90))
            }
        }
    }
}

private struct Triangle: Shape {
    func path(in r: CGRect) -> Path {
        Path { p in p.move(to: CGPoint(x: r.midX, y: r.maxY)); p.addLine(to: CGPoint(x: r.minX, y: r.minY)); p.addLine(to: CGPoint(x: r.maxX, y: r.minY)); p.closeSubpath() }
    }
}
