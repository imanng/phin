import Foundation

final class PowerOverrideGrantController: @unchecked Sendable {
    typealias Completion = @Sendable (NSDictionary) -> Void

    private let queue = DispatchQueue(label: "dev.anng.phin.power-override-grant")
    private let client = PowerHelperClient()
    private var grantID: String?
    private var renewalTimer: DispatchSourceTimer?
    private var renewalFailure: NSDictionary?

    var onRenewalFailure: (@Sendable (String) -> Void)?

    init() {}

    deinit {
        renewalTimer?.cancel()
        client.invalidate()
    }

    func acquire(completion: @escaping Completion) {
        queue.async { [self] in
            let result = client.call(operation: "acquire") { proxy, done in
                proxy.acquireOverride(reply: done)
            }
            if result["ok"] as? Bool == true,
               let id = result["grant_id"] as? String {
                grantID = id
                renewalFailure = nil
                startRenewalTimerLocked()
            }
            completion(result)
        }
    }

    func release(completion: @escaping Completion) {
        queue.async { [self] in
            renewalTimer?.cancel()
            renewalTimer = nil
            guard let grantID else {
                completion([
                    "ok": true,
                    "operation": "release",
                    "detail": "no active override grant; already released",
                    "at": ISO8601DateFormatter().string(from: Date())
                ])
                return
            }
            let result = client.call(operation: "release", timeout: 10) { proxy, done in
                proxy.releaseOverride(grantID: grantID, reply: done)
            }
            if result["ok"] as? Bool == true {
                self.grantID = nil
            }
            completion(result)
        }
    }

    func setBatteryLowPowerMode(enabled: Bool, completion: @escaping Completion) {
        queue.async { [self] in
            guard let grantID else {
                completion([
                    "ok": false,
                    "operation": "set_battery_low_power_mode",
                    "detail": "no active override grant",
                    "at": ISO8601DateFormatter().string(from: Date())
                ])
                return
            }
            let result = client.call(operation: "set_battery_low_power_mode", timeout: 10) { proxy, done in
                proxy.setBatteryLowPowerMode(enabled: enabled, grantID: grantID, reply: done)
            }
            completion(result)
        }
    }

    func sleepNow(completion: @escaping Completion) {
        queue.async { [self] in
            let result = client.call(operation: "sleep_now", timeout: 5) { proxy, done in
                proxy.sleepNow(reply: done)
            }
            completion(result)
        }
    }

    func status(completion: @escaping Completion) {
        queue.async { [self] in
            let result: NSDictionary
            if let renewalFailure {
                result = renewalFailure
            } else {
                result = [
                    "ok": grantID != nil,
                    "operation": "grant_controller_status",
                    "grant_id": grantID ?? NSNull(),
                    "renewal_active": renewalTimer != nil,
                    "at": ISO8601DateFormatter().string(from: Date())
                ]
            }
            completion(result)
        }
    }

    private func startRenewalTimerLocked() {
        renewalTimer?.cancel()
        let timer = DispatchSource.makeTimerSource(queue: queue)
        timer.schedule(deadline: .now() + 4, repeating: 4)
        timer.setEventHandler { [weak self] in
            self?.renewNow()
        }
        timer.resume()
        renewalTimer = timer
    }

    private func renewNow() {
        guard let grantID else { return }
        let result = client.call(operation: "renew") { proxy, done in
            proxy.renewOverride(grantID: grantID, reply: done)
        }
        if result["ok"] as? Bool != true {
            renewalFailure = result
            renewalTimer?.cancel()
            renewalTimer = nil
            let detail = result["detail"] as? String ?? "override grant renewal failed"
            onRenewalFailure?(detail)
        }
    }
}
