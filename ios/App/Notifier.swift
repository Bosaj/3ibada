import Foundation
import UserNotifications
import IbadaKit

/// iOS keeps at most 64 pending local notifications, so the next ~60 alerts are
/// scheduled and the list is rebuilt whenever the app opens or settings change.
enum Notifier {
    static let limit = 60

    static func requestPermission() async -> Bool {
        (try? await UNUserNotificationCenter.current().requestAuthorization(options: [.alert, .sound, .badge])) ?? false
    }

    static func isAllowed() async -> Bool {
        let s = await UNUserNotificationCenter.current().notificationSettings()
        return s.authorizationStatus == .authorized || s.authorizationStatus == .provisional
    }

    static func schedule(settings s: Settings, store: Store) async {
        let center = UNUserNotificationCenter.current()
        if !(await isAllowed()) { guard await requestPermission() else { return } }
        center.removeAllPendingNotificationRequests()

        let tz = s.location.timeZone
        let now = Date()
        let start = YMD.today(in: tz)
        var pending: [(Date, Alert)] = []
        for i in 0..<8 where pending.count < limit {
            let d = start.adding(i)
            let today = store.day(s.location, d), tomorrow = store.day(s.location, d.adding(1))
            for a in Reminders.forDay(today, tomorrow: tomorrow, s) {
                let at = d.instant(minute: a.minute, tz: tz)
                if at > now { pending.append((at, a)) }
            }
        }
        // A bundled `adhan.caf` (under 30 s) is used when present; otherwise the system sound.
        let adhan: UNNotificationSound = Bundle.main.url(forResource: "adhan", withExtension: "caf") != nil
            ? UNNotificationSound(named: UNNotificationSoundName("adhan.caf")) : .default
        for (at, a) in pending.sorted(by: { $0.0 < $1.0 }).prefix(limit) {
            let content = UNMutableNotificationContent()
            content.title = "\(a.title) · \(formatHM(a.minute, hour24: s.hour24))"
            content.body = a.body
            content.sound = a.sound ? adhan : nil
            content.interruptionLevel = a.sound ? .timeSensitive : .active
            let trigger = UNTimeIntervalNotificationTrigger(timeInterval: max(1, at.timeIntervalSinceNow), repeats: false)
            try? await center.add(UNNotificationRequest(identifier: a.id, content: content, trigger: trigger))
        }
    }
}
