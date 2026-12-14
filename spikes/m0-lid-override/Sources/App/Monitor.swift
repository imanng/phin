import AppKit
import CoreGraphics
import Foundation
import IOKit
import IOKit.ps
import IOKit.pwr_mgt
import MachO

private enum PowerMessage {
    static let canSystemSleep: UInt32 = 0xe0000270
    static let systemWillSleep: UInt32 = 0xe0000280
    static let systemWillNotSleep: UInt32 = 0xe0000290
    static let systemWillPowerOn: UInt32 = 0xe0000320
    static let systemHasPoweredOn: UInt32 = 0xe0000300
}

private enum MachClock {
    static let timebase: mach_timebase_info_data_t = {
        var info = mach_timebase_info_data_t()
        mach_timebase_info(&info)
        return info
    }()

    static func seconds(_ ticks: UInt64) -> Double {
        Double(ticks) * Double(timebase.numer) / Double(timebase.denom) / 1_000_000_000
    }

    static func continuousSeconds() -> Double {
        seconds(mach_continuous_time())
    }

    static func absoluteSeconds() -> Double {
        seconds(mach_absolute_time())
    }
}

private enum SystemFacts {
    static func lidClosed() -> Bool? {
        let service = IOServiceGetMatchingService(kIOMainPortDefault, IOServiceMatching("IOPMrootDomain"))
        guard service != 0 else { return nil }
        defer { IOObjectRelease(service) }
        guard let property = IORegistryEntryCreateCFProperty(service, "AppleClamshellState" as CFString, kCFAllocatorDefault, 0) else {
            return nil
        }
        if let value = property.takeRetainedValue() as? Bool {
            return value
        }
        if let value = property.takeRetainedValue() as? NSNumber {
            return value.boolValue
        }
        return nil
    }

    static func screenLocked() -> Bool {
        guard let dictionary = CGSessionCopyCurrentDictionary() as? [String: Any],
              let value = dictionary["CGSSessionScreenIsLocked"] else {
            return false
        }
        if let locked = value as? Bool { return locked }
        if let locked = value as? NSNumber { return locked.boolValue }
        return false
    }

    static func displays() -> [String: Any] {
        var count: UInt32 = 0
        CGGetActiveDisplayList(0, nil, &count)
        var ids = [CGDirectDisplayID](repeating: 0, count: Int(count))
        CGGetActiveDisplayList(count, &ids, &count)
        let externalCount = ids.filter { CGDisplayIsBuiltin($0) == 0 }.count
        return [
            "total": ids.count,
            "external": externalCount,
            "builtin": ids.count - externalCount
        ]
    }

    static func power() -> [String: Any] {
        let snapshot = IOPSCopyPowerSourcesInfo().takeRetainedValue()
        let type = IOPSGetProvidingPowerSourceType(snapshot)?.takeUnretainedValue() as String?
        var result: [String: Any] = [
            "providing_source": type ?? NSNull()
        ]
        let sources = IOPSCopyPowerSourcesList(snapshot).takeRetainedValue() as Array
        for source in sources {
            guard let description = IOPSGetPowerSourceDescription(snapshot, source).takeUnretainedValue() as? [String: Any] else { continue }
            if (description[kIOPSTypeKey] as? String) == kIOPSInternalBatteryType as String {
                result["battery_percent"] = description[kIOPSCurrentCapacityKey] as? Int ?? NSNull()
                result["battery_charging"] = description["IsCharging"] as? Bool ?? false
            }
        }
        return result
    }

    static func batteryTemperature() -> [String: Any] {
        if let packReading = readBatteryPackTemperature() {
            return packReading
        }
        if let legacyReading = readLegacyBatteryTemperature() {
            return legacyReading
        }
        return ["reported": false]
    }

    private static func readBatteryPackTemperature() -> [String: Any]? {
        var iterator = io_iterator_t()
        guard IOServiceGetMatchingServices(kIOMainPortDefault, IOServiceMatching("AppleSmartBatteryPack"), &iterator) == KERN_SUCCESS else {
            return nil
        }
        defer { IOObjectRelease(iterator) }

        while case let service = IOIteratorNext(iterator), service != 0 {
            defer { IOObjectRelease(service) }
            guard let property = IORegistryEntryCreateCFProperty(service, "BatteryData" as CFString, kCFAllocatorDefault, 0) else {
                continue
            }
            guard let batteryData = property.takeRetainedValue() as? NSDictionary,
                  let raw = batteryData["Temperature"] as? NSNumber else {
                continue
            }
            return [
                "reported": true,
                "source": "AppleSmartBatteryPack.BatteryData.Temperature",
                "raw": raw.intValue,
                "celsius": Double(raw.intValue) / 100.0
            ]
        }
        return nil
    }

    private static func readLegacyBatteryTemperature() -> [String: Any]? {
        let service = IOServiceGetMatchingService(kIOMainPortDefault, IOServiceMatching("AppleSmartBattery"))
        guard service != 0 else { return nil }
        defer { IOObjectRelease(service) }
        guard let property = IORegistryEntryCreateCFProperty(service, "Temperature" as CFString, kCFAllocatorDefault, 0),
              let raw = property.takeRetainedValue() as? NSNumber else {
            return nil
        }
        return [
            "reported": true,
            "source": "AppleSmartBattery.Temperature",
            "raw": raw.intValue,
            "celsius": Double(raw.intValue) / 100.0
        ]
    }

    static func snapshot() -> [String: Any] {
        [
            "lid_closed": jsonNullable(lidClosed()),
            "screen_locked": screenLocked(),
            "displays": displays(),
            "power": power(),
            "battery_temperature": batteryTemperature()
        ]
    }
}

private enum ScreenLocker {
    private static let loginFrameworkPath = "/System/Library/PrivateFrameworks/login.framework/Versions/Current/login"

    static func canResolvePrivateLock() -> Bool {
        guard let handle = dlopen(loginFrameworkPath, RTLD_NOW) else { return false }
        defer { dlclose(handle) }
        return dlsym(handle, "SACLockScreenImmediate") != nil
    }

    static func lockUsingPrivateCall() -> Bool {
        guard let handle = dlopen(loginFrameworkPath, RTLD_NOW) else { return false }
        defer { dlclose(handle) }
        guard let symbol = dlsym(handle, "SACLockScreenImmediate") else { return false }
        typealias LockFunction = @convention(c) () -> Void
        let lock = unsafeBitCast(symbol, to: LockFunction.self)
        lock()
        return true
    }
}

private enum ScreenLockFallback {
    static func status() -> [String: Any] {
        do {
            let result = try ProcessRunner.run(path: "/usr/sbin/sysadminctl", arguments: ["-screenLock", "status"], requireSuccess: false)
            let detail = [result.stdout, result.stderr]
                .map { $0.trimmingCharacters(in: .whitespacesAndNewlines) }
                .filter { !$0.isEmpty }
                .joined(separator: " | ")
            let lower = detail.lowercased()
            var immediate = false
            if lower.contains("immediate") {
                immediate = true
            } else if lower.contains("off") {
                immediate = false
            } else if let range = lower.range(of: "delay is ") {
                let suffix = lower[range.upperBound...]
                let numberText = suffix.prefix { $0.isNumber }
                immediate = Int(numberText) == 0
            }
            return [
                "available": result.terminationStatus == 0,
                "detail": detail,
                "immediate_password_required": immediate,
                "allows_lid_closed_without_self_lock": result.terminationStatus == 0 && immediate
            ]
        } catch {
            return [
                "available": false,
                "detail": error.localizedDescription,
                "immediate_password_required": false,
                "allows_lid_closed_without_self_lock": false
            ]
        }
    }
}

private final class EventLog {
    private let url: URL
    private let handle: FileHandle
    private let formatter = ISO8601DateFormatter()

    init(path: String) throws {
        url = URL(fileURLWithPath: path)
        try FileManager.default.createDirectory(at: url.deletingLastPathComponent(), withIntermediateDirectories: true)
        if !FileManager.default.fileExists(atPath: url.path) {
            FileManager.default.createFile(atPath: url.path, contents: nil)
        }
        handle = try FileHandle(forWritingTo: url)
        handle.seekToEndOfFile()
        formatter.formatOptions = [.withInternetDateTime, .withFractionalSeconds]
    }

    func log(_ event: String, details: [String: Any] = [:]) {
        var payload = details
        payload["event"] = event
        payload["wall_time"] = formatter.string(from: Date())
        payload["wall_seconds"] = Date().timeIntervalSince1970
        payload["mach_continuous_seconds"] = MachClock.continuousSeconds()
        payload["mach_absolute_seconds"] = MachClock.absoluteSeconds()
        guard JSONSerialization.isValidJSONObject(payload),
              let data = try? JSONSerialization.data(withJSONObject: payload, options: [.sortedKeys]) else {
            return
        }
        handle.write(data)
        handle.write(Data([0x0a]))
        try? handle.synchronize()
        if event != "heartbeat" {
            print("\(payload["wall_time"] ?? "") \(event)")
        }
    }

    func close() {
        try? handle.close()
    }
}

private final class M0Monitor {
    private let log: EventLog
    private let client: HelperClient?
    private let selfLock: Bool
    private let simulateLockConfirmationFailure: Bool
    private var grantID: String?
    private var lastLidClosed: Bool?
    private var lockAttemptedForThisClose = false
    private var lockFailureReleaseAttempted = false
    private var lidNotificationPort: IONotificationPortRef?
    private var lidNotifier: io_object_t = 0
    private var powerNotificationPort: IONotificationPortRef?
    private var powerNotifier: io_object_t = 0
    private var powerRootPort: io_connect_t = 0
    private var workspaceObservers: [NSObjectProtocol] = []
    private var sawSleepNotification = false
    private var sawWakeNotification = false

    init(log: EventLog, client: HelperClient?, selfLock: Bool, simulateLockConfirmationFailure: Bool = false) {
        self.log = log
        self.client = client
        self.selfLock = selfLock
        self.simulateLockConfirmationFailure = simulateLockConfirmationFailure
    }

    func run(duration: TimeInterval, acquireOverride: Bool, releaseAtEnd: Bool, postReleaseObserve: TimeInterval) -> Int {
        log.log("monitor_start", details: [
            "duration_seconds": duration,
            "self_lock": selfLock,
            "simulate_lock_confirmation_failure": simulateLockConfirmationFailure,
            "acquire_override": acquireOverride,
            "initial_facts": SystemFacts.snapshot()
        ])

        if acquireOverride, !selfLock {
            let fallback = ScreenLockFallback.status()
            log.log("self_lock_fallback_check", details: fallback)
            guard fallback["allows_lid_closed_without_self_lock"] as? Bool == true else {
                log.log("monitor_abort", details: [
                    "reason": "self-lock disabled and sysadminctl does not require an immediate password",
                    "fallback": fallback
                ])
                return 1
            }
        }

        if acquireOverride {
            guard acquire(client: client) else {
                log.log("monitor_abort", details: ["reason": "acquire failed"])
                return 1
            }
        }

        let lidNotificationsStarted = startLidNotifications()
        let powerNotificationsStarted = startPowerNotifications()
        log.log("notifications_started", details: [
            "lid_interest_notifications": lidNotificationsStarted,
            "sleep_wake_notifications": powerNotificationsStarted
        ])

        lastLidClosed = SystemFacts.lidClosed()
        let deadline = Date().addingTimeInterval(duration)
        var nextHeartbeat = Date()
        var nextRenewal = Date().addingTimeInterval(5)
        var heartbeatCount = 0

        while Date() < deadline {
            pollLidState()
            let now = Date()
            if now >= nextHeartbeat {
                heartbeatCount += 1
                log.log("heartbeat", details: [
                    "sequence": heartbeatCount,
                    "facts": SystemFacts.snapshot()
                ])
                nextHeartbeat = now.addingTimeInterval(1)
            }
            if grantID != nil, now >= nextRenewal {
                renewGrant()
                nextRenewal = now.addingTimeInterval(5)
            }
            RunLoop.current.run(until: Date().addingTimeInterval(0.2))
        }

        if sawSleepNotification, !sawWakeNotification {
            log.log("wake_notification_wait_start", details: ["timeout_seconds": 8])
            let wakeDeadline = Date().addingTimeInterval(8)
            while Date() < wakeDeadline, !sawWakeNotification {
                RunLoop.current.run(until: Date().addingTimeInterval(0.2))
            }
            log.log("wake_notification_wait_complete", details: ["wake_notification_seen": sawWakeNotification])
        } else {
            RunLoop.current.run(until: Date().addingTimeInterval(0.5))
        }
        pollLidState()
        heartbeatCount += 1
        log.log("heartbeat", details: [
            "sequence": heartbeatCount,
            "facts": SystemFacts.snapshot(),
            "final_after_duration": true
        ])
        log.log("monitor_duration_complete", details: [
            "heartbeats": heartbeatCount,
            "facts": SystemFacts.snapshot()
        ])

        var exitCode = 0
        if releaseAtEnd, grantID != nil {
            exitCode = releaseOverride(reason: "test duration complete") ? 0 : 1
        }

        if postReleaseObserve > 0 {
            log.log("post_release_observe_start", details: ["duration_seconds": postReleaseObserve])
            let observeDeadline = Date().addingTimeInterval(postReleaseObserve)
            while Date() < observeDeadline {
                pollLidState()
                let now = Date()
                if now >= nextHeartbeat {
                    heartbeatCount += 1
                    log.log("heartbeat", details: [
                        "sequence": heartbeatCount,
                        "facts": SystemFacts.snapshot(),
                        "post_release": true
                    ])
                    nextHeartbeat = now.addingTimeInterval(1)
                }
                RunLoop.current.run(until: Date().addingTimeInterval(0.2))
            }
            RunLoop.current.run(until: Date().addingTimeInterval(0.5))
            pollLidState()
            heartbeatCount += 1
            log.log("heartbeat", details: [
                "sequence": heartbeatCount,
                "facts": SystemFacts.snapshot(),
                "post_release": true,
                "final_after_post_release_observe": true
            ])
            log.log("post_release_observe_complete", details: [
                "heartbeats": heartbeatCount,
                "facts": SystemFacts.snapshot()
            ])
        }

        log.log("monitor_end", details: ["exit_code": exitCode])
        return exitCode
    }

    private func acquire(client: HelperClient?) -> Bool {
        guard let client else {
            log.log("acquire_error", details: ["detail": "no helper client"])
            return false
        }
        let result = client.call(operation: "acquire") { proxy, done in
            proxy.acquireOverride(reply: done)
        }
        log.log("override_acquire_result", details: ["result": result])
        guard result["ok"] as? Bool == true, let grantID = result["grant_id"] as? String else {
            return false
        }
        self.grantID = grantID
        return true
    }

    private func renewGrant() {
        guard let client, let grantID else { return }
        let result = client.call(operation: "renew") { proxy, done in
            proxy.renewOverride(grantID: grantID, reply: done)
        }
        log.log("override_renew_result", details: ["result": result])
    }

    @discardableResult
    private func releaseOverride(reason: String) -> Bool {
        guard let client, let grantID else { return false }
        let result = client.call(operation: "release", timeout: 10) { proxy, done in
            proxy.releaseOverride(grantID: grantID, reply: done)
        }
        log.log("override_release_result", details: ["reason": reason, "result": result])
        if result["ok"] as? Bool == true {
            self.grantID = nil
            return true
        }
        return false
    }

    private func startLidNotifications() -> Bool {
        let service = IOServiceGetMatchingService(kIOMainPortDefault, IOServiceMatching("IOPMrootDomain"))
        guard service != 0 else { return false }
        defer { IOObjectRelease(service) }

        guard let port = IONotificationPortCreate(kIOMainPortDefault) else { return false }
        lidNotificationPort = port
        let source = IONotificationPortGetRunLoopSource(port).takeUnretainedValue()
        CFRunLoopAddSource(CFRunLoopGetCurrent(), source, .commonModes)

        let callback: IOServiceInterestCallback = { refcon, _, messageType, _ in
            guard let refcon else { return }
            let monitor = Unmanaged<M0Monitor>.fromOpaque(refcon).takeUnretainedValue()
            monitor.handleLidInterest(messageType: messageType)
        }
        let result = IOServiceAddInterestNotification(
            port,
            service,
            kIOGeneralInterest,
            callback,
            Unmanaged.passUnretained(self).toOpaque(),
            &lidNotifier
        )
        return result == KERN_SUCCESS
    }

    private func handleLidInterest(messageType: UInt32) {
        log.log("lid_interest_notification", details: [
            "message_type": messageType,
            "lid_closed": jsonNullable(SystemFacts.lidClosed())
        ])
        pollLidState()
    }

    private func pollLidState() {
        let current = SystemFacts.lidClosed()
        guard current != lastLidClosed else { return }
        let previous = lastLidClosed
        lastLidClosed = current
        log.log("lid_state_changed", details: [
            "previous": jsonNullable(previous),
            "current": jsonNullable(current),
            "facts": SystemFacts.snapshot()
        ])

        if current == true {
            if selfLock, !lockAttemptedForThisClose {
                lockAttemptedForThisClose = true
                attemptSelfLockAndConfirm()
            }
        } else if current == false {
            lockAttemptedForThisClose = false
            lockFailureReleaseAttempted = false
        }
    }

    private func attemptSelfLockAndConfirm() {
        log.log("self_lock_attempt", details: ["method": "SACLockScreenImmediate"])
        let symbolResolved = ScreenLocker.lockUsingPrivateCall()
        log.log("self_lock_symbol", details: ["resolved": symbolResolved])

        var confirmed = false
        let deadline = Date().addingTimeInterval(5)
        while Date() < deadline {
            if SystemFacts.screenLocked() {
                confirmed = true
                break
            }
            usleep(100_000)
        }
        if simulateLockConfirmationFailure {
            confirmed = false
        }
        log.log("self_lock_confirmation", details: [
            "confirmed": confirmed,
            "screen_locked": SystemFacts.screenLocked(),
            "simulated_confirmation_failure": simulateLockConfirmationFailure
        ])

        if !confirmed, !lockFailureReleaseAttempted {
            lockFailureReleaseAttempted = true
            log.log("self_lock_failed_releasing_override", details: ["detail": "lock confirmation failed within five seconds"])
            _ = releaseOverride(reason: "self-lock confirmation failed")
        }
    }

    private func startPowerNotifications() -> Bool {
        let workspaceCenter = NSWorkspace.shared.notificationCenter
        workspaceObservers.append(workspaceCenter.addObserver(forName: NSWorkspace.willSleepNotification, object: nil, queue: nil) { [weak self] _ in
            self?.sawSleepNotification = true
            self?.log.log("workspace_power_notification", details: [
                "name": "will_sleep",
                "facts": SystemFacts.snapshot()
            ])
        })
        workspaceObservers.append(workspaceCenter.addObserver(forName: NSWorkspace.didWakeNotification, object: nil, queue: nil) { [weak self] _ in
            self?.sawWakeNotification = true
            self?.log.log("workspace_power_notification", details: [
                "name": "did_wake",
                "facts": SystemFacts.snapshot()
            ])
        })

        let callback: IOServiceInterestCallback = { refcon, _, messageType, messageArgument in
            guard let refcon else { return }
            let monitor = Unmanaged<M0Monitor>.fromOpaque(refcon).takeUnretainedValue()
            monitor.handlePowerMessage(messageType: messageType, messageArgument: messageArgument)
        }
        powerRootPort = IORegisterForSystemPower(
            Unmanaged.passUnretained(self).toOpaque(),
            &powerNotificationPort,
            callback,
            &powerNotifier
        )
        guard powerRootPort != 0, let powerNotificationPort else { return false }
        let source = IONotificationPortGetRunLoopSource(powerNotificationPort).takeUnretainedValue()
        CFRunLoopAddSource(CFRunLoopGetCurrent(), source, .commonModes)
        return true
    }

    private func handlePowerMessage(messageType: UInt32, messageArgument: UnsafeMutableRawPointer?) {
        let name: String
        switch messageType {
        case PowerMessage.canSystemSleep: name = "can_system_sleep"
        case PowerMessage.systemWillSleep: name = "system_will_sleep"
        case PowerMessage.systemWillNotSleep: name = "system_will_not_sleep"
        case PowerMessage.systemWillPowerOn: name = "system_will_power_on"
        case PowerMessage.systemHasPoweredOn: name = "system_has_powered_on"
        default: name = "unknown_power_message"
        }
        if messageType == PowerMessage.systemWillSleep || messageType == PowerMessage.canSystemSleep {
            sawSleepNotification = true
        }
        if messageType == PowerMessage.systemWillPowerOn || messageType == PowerMessage.systemHasPoweredOn {
            sawWakeNotification = true
        }
        log.log("power_notification", details: [
            "name": name,
            "message_type": messageType,
            "facts": SystemFacts.snapshot()
        ])
        if messageType == PowerMessage.canSystemSleep || messageType == PowerMessage.systemWillSleep {
            let notificationID = Int(bitPattern: messageArgument)
            let result = IOAllowPowerChange(powerRootPort, notificationID)
            log.log("power_change_allowed", details: [
                "name": name,
                "result": result
            ])
        }
    }
}

func runM0Monitor(arguments: [String], acquireOverride: Bool, selfLockDefault: Bool) throws -> Int {
    var duration: TimeInterval = 60
    var logPath = "m0-monitor.jsonl"
    var selfLock = selfLockDefault
    var releaseAtEnd = true
    var postReleaseObserve: TimeInterval = 0
    var simulateLockConfirmationFailure = false

    var index = 0
    while index < arguments.count {
        switch arguments[index] {
        case "--duration":
            index += 1
            guard index < arguments.count, let value = TimeInterval(arguments[index]), value > 0 else {
                throw NSError(domain: "PhinM0", code: 2, userInfo: [NSLocalizedDescriptionKey: "--duration needs a positive number of seconds"])
            }
            duration = value
        case "--log":
            index += 1
            guard index < arguments.count else {
                throw NSError(domain: "PhinM0", code: 2, userInfo: [NSLocalizedDescriptionKey: "--log needs a path"])
            }
            logPath = arguments[index]
        case "--self-lock":
            selfLock = true
        case "--no-self-lock":
            selfLock = false
        case "--simulate-lock-confirmation-failure":
            simulateLockConfirmationFailure = true
        case "--no-release":
            releaseAtEnd = false
        case "--post-release-observe":
            index += 1
            guard index < arguments.count, let value = TimeInterval(arguments[index]), value >= 0 else {
                throw NSError(domain: "PhinM0", code: 2, userInfo: [NSLocalizedDescriptionKey: "--post-release-observe needs a non-negative number of seconds"])
            }
            postReleaseObserve = value
        default:
            throw NSError(domain: "PhinM0", code: 2, userInfo: [NSLocalizedDescriptionKey: "unknown monitor argument: \(arguments[index])"])
        }
        index += 1
    }

    let eventLog = try EventLog(path: logPath)
    defer { eventLog.close() }
    let client = acquireOverride ? HelperClient() : nil
    defer { client?.invalidate() }
    let monitor = M0Monitor(log: eventLog, client: client, selfLock: selfLock, simulateLockConfirmationFailure: simulateLockConfirmationFailure)
    return monitor.run(duration: duration, acquireOverride: acquireOverride, releaseAtEnd: releaseAtEnd, postReleaseObserve: postReleaseObserve)
}

func currentFactsJSON() -> NSDictionary {
    [
        "ok": true,
        "operation": "facts",
        "detail": "current platform facts",
        "facts": SystemFacts.snapshot()
    ]
}

func screenLockStatusJSON() -> NSDictionary {
    do {
        let result = try ProcessRunner.run(path: "/usr/sbin/sysadminctl", arguments: ["-screenLock", "status"], requireSuccess: false)
        let stdout = result.stdout.trimmingCharacters(in: .whitespacesAndNewlines)
        let stderr = result.stderr.trimmingCharacters(in: .whitespacesAndNewlines)
        let detail = [stdout, stderr].filter { !$0.isEmpty }.joined(separator: " | ")
        return [
            "ok": result.terminationStatus == 0,
            "operation": "screen_lock_status",
            "detail": detail,
            "stderr": stderr,
            "exit_status": result.terminationStatus,
            "screen_locked_now": SystemFacts.screenLocked()
        ]
    } catch {
        return errorJSON(operation: "screen_lock_status", error: error)
    }
}

func selfLockProbeJSON() -> NSDictionary {
    let resolved = ScreenLocker.canResolvePrivateLock()
    return [
        "ok": resolved,
        "operation": "self_lock_probe",
        "detail": resolved ? "SACLockScreenImmediate resolves; it was not called" : "SACLockScreenImmediate could not be resolved"
    ]
}

func lockScreenNowForTest() -> NSDictionary {
    let resolved = ScreenLocker.lockUsingPrivateCall()
    return [
        "ok": resolved,
        "operation": "test_self_lock",
        "detail": resolved ? "SACLockScreenImmediate resolved and was called" : "SACLockScreenImmediate could not be resolved"
    ]
}
