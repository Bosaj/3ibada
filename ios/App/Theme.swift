import SwiftUI

/// The "departures board" palette shared with the Windows app: paper and ink,
/// Majorelle blue for anything live, one saffron marker for the next prayer.
enum Palette {
    static let page = Color(light: 0xF2EEE6, dark: 0x0E0F12)
    static let panel = Color(light: 0xFBF9F4, dark: 0x16181C)
    static let ink = Color(light: 0x15130F, dark: 0xEDE8DC)
    static let muted = Color(light: 0x6F695E, dark: 0x8D8A80)
    static let rule = Color(light: 0xD6CFC0, dark: 0x2A2D33)
    static let accent = Color(light: 0x2B35B0, dark: 0x8E9BFF)
    static let saffron = Color(light: 0xD99A00, dark: 0xF2B632)
}

extension Color {
    init(hex: UInt32) {
        self.init(red: Double((hex >> 16) & 0xFF) / 255, green: Double((hex >> 8) & 0xFF) / 255, blue: Double(hex & 0xFF) / 255)
    }
    init(light: UInt32, dark: UInt32) {
        self.init(UIColor { $0.userInterfaceStyle == .dark ? UIColor(Color(hex: dark)) : UIColor(Color(hex: light)) })
    }
}

extension Font {
    /// Condensed, tabular numerals: the board's digits never jitter while counting down.
    static func board(_ size: CGFloat, _ weight: Font.Weight = .semibold) -> Font {
        .system(size: size, weight: weight).width(.condensed).monospacedDigit()
    }
}

/// Small upper-case section label.
struct Kicker: View {
    let text: String
    var color: Color = Palette.muted
    var body: some View {
        Text(text.uppercased()).font(.caption.weight(.semibold)).tracking(0.6).foregroundStyle(color)
    }
}

/// One row of the six-time ledger, with the saffron bar on the next prayer.
struct LedgerRow: View {
    let name: String
    let time: String
    var isNext = false
    var dimmed = false
    var size: CGFloat = 20
    var body: some View {
        HStack(spacing: 12) {
            Rectangle().fill(isNext ? Palette.saffron : .clear).frame(width: 3)
            Text(name).font(.system(size: size * 0.85, weight: isNext ? .bold : .semibold))
            Spacer()
            Text(time).font(.board(size, isNext ? .bold : .medium))
        }
        .foregroundStyle(dimmed ? Palette.muted : Palette.ink)
        .padding(.vertical, 10)
        .overlay(alignment: .bottom) { Rectangle().fill(Palette.rule).frame(height: 1) }
    }
}
