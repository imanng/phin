import Foundation
@preconcurrency import UserNotifications

enum SafetyNotifications {
    static func stopComing(reason: StopReason, inSeconds: UInt64) {
        let title = if inSeconds == 60 {
            String(localized: "notification.safety_stop.minute.title")
        } else {
            String(format: String(localized: "notification.safety_stop.seconds.title"), inSeconds)
        }
        send(
            identifier: "safety-stop-coming-\(reason)",
            title: title,
            body: bodyText(for: reason)
        )
    }

    static func stopped(reason: StopReason) {
        send(
            identifier: "safety-stopped-\(reason)",
            title: String(localized: "notification.safety_stopped.title"),
            body: bodyText(for: reason)
        )
    }

    static func requestPermission() {
        guard Bundle.main.bundleIdentifier != nil else { return }
        UNUserNotificationCenter.current().requestAuthorization(options: [.alert, .sound]) { _, _ in }
    }

    private static func send(identifier: String, title: String, body: String) {
        guard Bundle.main.bundleIdentifier != nil else { return }
        let center = UNUserNotificationCenter.current()
        center.getNotificationSettings { settings in
            guard settings.authorizationStatus == .authorized || settings.authorizationStatus == .provisional else {
                return
            }
            let content = UNMutableNotificationContent()
            content.title = title
            content.body = body
            content.sound = .default
            let request = UNNotificationRequest(identifier: identifier, content: content, trigger: nil)
            center.add(request) { error in
                if let error {
                    print("phin: couldn't post a safety notification: \(error.localizedDescription)")
                }
            }
        }
    }

    private static func bodyText(for reason: StopReason) -> String {
        switch reason {
        case .batteryFloor:
            String(localized: "notification.safety.battery.body")
        case .heat:
            String(localized: "notification.safety.heat.body")
        case .batteryTemp:
            String(localized: "notification.safety.battery_temp.body")
        case .timer, .userStop, .maxTime, .powerLost, .lockFailed, .macSleep:
            String(localized: "notification.safety.generic.body")
        }
    }
}
