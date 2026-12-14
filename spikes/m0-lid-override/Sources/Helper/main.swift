import Foundation
import OSLog
import SystemConfiguration

private let logger = Logger(subsystem: PhinM0Constants.helperBundleID, category: "helper")

private func iso8601(_ date: Date) -> String {
    let formatter = ISO8601DateFormatter()
    formatter.formatOptions = [.withInternetDateTime, .withFractionalSeconds]
    return formatter.string(from: date)
}

private func resultDictionary(ok: Bool, operation: String, detail: String, extra: [String: Any?] = [:]) -> NSDictionary {
    var dictionary: [String: Any] = [
        "ok": ok,
        "operation": operation,
        "detail": detail,
        "at": iso8601(Date())
    ]
    for (key, value) in extra {
        dictionary[key] = value ?? NSNull()
    }
    return dictionary as NSDictionary
}

private func fileAttributesDictionary(path: String) -> [String: Any] {
    guard let attributes = try? FileManager.default.attributesOfItem(atPath: path) else {
        return ["exists": false]
    }
    return [
        "exists": true,
        "owner_account_id": (attributes[.ownerAccountID] as? NSNumber)?.intValue ?? NSNull(),
        "group_owner_account_id": (attributes[.groupOwnerAccountID] as? NSNumber)?.intValue ?? NSNull(),
        "owner_account_name": (attributes[.ownerAccountName] as? String) ?? NSNull(),
        "group_owner_account_name": (attributes[.groupOwnerAccountName] as? String) ?? NSNull(),
        "posix_permissions_octal": String((attributes[.posixPermissions] as? NSNumber)?.intValue ?? 0, radix: 8)
    ]
}

private func powerSnapshotDictionary(_ snapshot: PowerSettingsSnapshot) -> [String: Any] {
    [
        "disablesleep": snapshot.disableSleep,
        "battery_lowpowermode": snapshot.batteryLowPowerMode ?? NSNull(),
        "ac_lowpowermode": snapshot.acLowPowerMode ?? NSNull()
    ]
}

private func uidForProcess(_ pid: pid_t) -> uid_t? {
    var mib: [Int32] = [CTL_KERN, KERN_PROC, KERN_PROC_PID, Int32(pid)]
    var info = kinfo_proc()
    var size = MemoryLayout<kinfo_proc>.stride
    let result = sysctl(&mib, u_int(mib.count), &info, &size, nil, 0)
    guard result == 0, size > 0 else { return nil }
    return info.kp_eproc.e_ucred.cr_uid
}

private func activeConsoleUID() -> uid_t? {
    var uid: uid_t = 0
    var gid: gid_t = 0
    guard SCDynamicStoreCopyConsoleUser(nil, &uid, &gid) != nil else { return nil }
    return uid
}

private struct CallerContext {
    var pid: pid_t
    var uid: uid_t
    var consoleUID: uid_t

    static func make(connection: NSXPCConnection) -> CallerContext? {
        let pid = connection.processIdentifier
        guard let uid = uidForProcess(pid), let consoleUID = activeConsoleUID() else { return nil }
        return CallerContext(pid: pid, uid: uid, consoleUID: consoleUID)
    }

    var ownsActiveDesktopSession: Bool {
        uid == consoleUID
    }
}

private struct Grant {
    var id: UUID
    var owner: ObjectIdentifier
    var expiresAt: Date
    var connectionOpen: Bool
}

private final class GrantManager {
    static let shared = GrantManager()

    let queue = DispatchQueue(label: "\(PhinM0Constants.helperBundleID).state")
    private let store = JournalStore(directoryPath: PhinM0Constants.journalDirectoryPath)
    private var activeGrant: Grant?
    private var expiryTimer: DispatchSourceTimer?

    private init() {}

    func startExpiryEnforcement() {
        let timer = DispatchSource.makeTimerSource(queue: queue)
        timer.schedule(deadline: .now() + 1, repeating: 1)
        timer.setEventHandler { [weak self] in
            self?.enforceGrantExpiryLocked()
        }
        timer.resume()
        expiryTimer = timer
    }

    func ping(connection: NSXPCConnection) -> NSDictionary {
        queue.sync {
            let caller = CallerContext.make(connection: connection)
            return resultDictionary(
                ok: true,
                operation: "ping",
                detail: "helper is reachable",
                extra: [
                    "helper_uid": getuid(),
                    "caller_pid": caller.map { Int($0.pid) } ?? NSNull(),
                    "caller_uid": caller.map { Int($0.uid) } ?? NSNull(),
                    "active_console_uid": caller.map { Int($0.consoleUID) } ?? NSNull(),
                    "caller_owns_active_desktop": caller?.ownsActiveDesktopSession ?? false,
                    "active_grant": activeGrant != nil
                ]
            )
        }
    }

    func status(connection: NSXPCConnection) -> NSDictionary {
        queue.sync {
            let caller = CallerContext.make(connection: connection)
            var journalDescription: [String: Any] = ["present": false]
            do {
                if let journal = try store.load() {
                    journalDescription = [
                        "present": true,
                        "state": journal.state,
                        "original_disablesleep": journal.originalDisableSleep,
                        "original_battery_lowpowermode": journal.originalBatteryLowPowerMode ?? NSNull(),
                        "original_ac_lowpowermode": journal.originalACLowPowerMode ?? NSNull(),
                        "updated_at": iso8601(journal.updatedAt)
                    ]
                }
            } catch {
                journalDescription = ["present": true, "state": "invalid", "error": error.localizedDescription]
            }

            var powerDescription: [String: Any] = [:]
            do {
                powerDescription = powerSnapshotDictionary(try PowerSettingsReader.readCurrent())
            } catch {
                powerDescription = ["error": error.localizedDescription]
            }

            return resultDictionary(
                ok: true,
                operation: "status",
                detail: "helper status",
                extra: [
                    "journal": journalDescription,
                    "power": powerDescription,
                    "grant": activeGrant.map { [
                        "id": $0.id.uuidString,
                        "expires_at": iso8601($0.expiresAt),
                        "connection_open": $0.connectionOpen
                    ] } ?? NSNull(),
                    "caller_owns_active_desktop": caller?.ownsActiveDesktopSession ?? false,
                    "journal_path": store.journalURL.path,
                    "journal_file_attributes": fileAttributesDictionary(path: store.journalURL.path),
                    "journal_directory_attributes": fileAttributesDictionary(path: PhinM0Constants.journalDirectoryPath)
                ]
            )
        }
    }

    func acquire(connection: NSXPCConnection) -> NSDictionary {
        queue.sync { acquireLocked(connection: connection) }
    }

    func renew(grantID: String, connection: NSXPCConnection) -> NSDictionary {
        queue.sync {
            if let failure = validationFailureIfAny(grantID: grantID, connection: connection, operation: "renew") {
                return failure
            }
            activeGrant?.expiresAt = Date().addingTimeInterval(PhinM0Constants.grantLifetime)
            return resultDictionary(
                ok: true,
                operation: "renew",
                detail: "grant renewed",
                extra: [
                    "grant_id": grantID,
                    "expires_at": activeGrant.map { iso8601($0.expiresAt) } ?? NSNull()
                ]
            )
        }
    }

    func release(grantID: String, connection: NSXPCConnection) -> NSDictionary {
        queue.sync {
            if let failure = validationFailureIfAny(grantID: grantID, connection: connection, operation: "release") {
                return failure
            }
            activeGrant = nil
            return restorePendingJournalLocked(operation: "release", reason: "released by caller")
        }
    }

    func recover(connection: NSXPCConnection) -> NSDictionary {
        queue.sync {
            guard validateCaller(connection: connection, operation: "recover") == nil else {
                return callerValidationFailure(connection: connection, operation: "recover")
            }
            return restorePendingJournalLocked(operation: "recover", reason: "manual recovery request")
        }
    }

    func setLowPowerMode(enabled: Bool, grantID: String, connection: NSXPCConnection) -> NSDictionary {
        queue.sync {
            if let failure = validationFailureIfAny(grantID: grantID, connection: connection, operation: "set_low_power_mode") {
                return failure
            }
            do {
                guard var journal = try store.load() else {
                    throw PowerControlError.missingJournal
                }
                let target = enabled ? 1 : 0
                journal.lowPowerModeSetByPhin = true
                journal.phinBatteryLowPowerMode = target
                journal.phinACLowPowerMode = target
                journal.updatedAt = Date()
                journal.lastError = nil
                try store.write(journal)

                try PowerControl.setLowPowerMode(battery: target, ac: target)
                try PowerControl.verifyLowPowerModes(battery: target, ac: target)
                let readback = try PowerSettingsReader.readCurrent()
                return resultDictionary(
                    ok: true,
                    operation: "set_low_power_mode",
                    detail: "Low Power Mode \(enabled ? "enabled" : "disabled") and verified",
                    extra: ["readback": powerSnapshotDictionary(readback)]
                )
            } catch {
                return resultDictionary(
                    ok: false,
                    operation: "set_low_power_mode",
                    detail: error.localizedDescription
                )
            }
        }
    }

    func connectionClosed(connection: NSXPCConnection) {
        queue.sync {
            if activeGrant?.owner == ObjectIdentifier(connection) {
                activeGrant?.connectionOpen = false
            }
        }
    }

    func recoverAtLaunch() -> NSDictionary {
        queue.sync {
            restorePendingJournalLocked(operation: "launch_recovery", reason: "helper launch")
        }
    }

    private func acquireLocked(connection: NSXPCConnection) -> NSDictionary {
        if let failure = callerValidationFailureOrNil(connection: connection, operation: "acquire") {
            return failure
        }
        if let grant = activeGrant, grant.connectionOpen, grant.expiresAt > Date() {
            return resultDictionary(
                ok: false,
                operation: "acquire",
                detail: "another override grant is already active",
                extra: ["grant_id": grant.id.uuidString, "expires_at": iso8601(grant.expiresAt)]
            )
        }
        activeGrant = nil

        do {
            if let existing = try store.load() {
                logger.warning("journal exists before acquire; restoring first, state=\(existing.state, privacy: .public)")
                let recovery = restorePendingJournalLocked(operation: "pre_acquire_recovery", reason: "stale journal before acquire")
                guard recovery["ok"] as? Bool == true else {
                    return resultDictionary(
                        ok: false,
                        operation: "acquire",
                        detail: "refusing a new grant because the previous journal could not be restored",
                        extra: ["recovery": recovery]
                    )
                }
            }

            let original = try PowerSettingsReader.readCurrent()
            var journal = LidOverrideJournal.applying(original: original)
            try store.write(journal)

            do {
                try PowerControl.setDisableSleep(1)
                try PowerControl.verifyDisableSleep(1)
                journal.state = "applied"
                journal.updatedAt = Date()
                journal.lastError = nil
                try store.write(journal)

                let grant = Grant(
                    id: UUID(),
                    owner: ObjectIdentifier(connection),
                    expiresAt: Date().addingTimeInterval(PhinM0Constants.grantLifetime),
                    connectionOpen: true
                )
                activeGrant = grant
                let readback = try PowerSettingsReader.readCurrent()
                logger.info("override acquired; grant=\(grant.id.uuidString, privacy: .public)")
                return resultDictionary(
                    ok: true,
                    operation: "acquire",
                    detail: "lid override applied and verified",
                    extra: [
                        "grant_id": grant.id.uuidString,
                        "expires_at": iso8601(grant.expiresAt),
                        "original": powerSnapshotDictionary(original),
                        "readback": powerSnapshotDictionary(readback),
                        "journal_path": store.journalURL.path,
                    "journal_file_attributes": fileAttributesDictionary(path: store.journalURL.path),
                    "journal_directory_attributes": fileAttributesDictionary(path: PhinM0Constants.journalDirectoryPath)
                    ]
                )
            } catch {
                journal.state = "restore_pending"
                journal.updatedAt = Date()
                journal.lastError = error.localizedDescription
                try? store.write(journal)
                let restoreResult = restorePendingJournalLocked(operation: "failed_acquire_restore", reason: "acquire failed")
                return resultDictionary(
                    ok: false,
                    operation: "acquire",
                    detail: "failed to apply or verify lid override: \(error.localizedDescription)",
                    extra: ["restore": restoreResult]
                )
            }
        } catch {
            return resultDictionary(ok: false, operation: "acquire", detail: error.localizedDescription)
        }
    }

    private func enforceGrantExpiryLocked() {
        guard let grant = activeGrant else { return }
        guard !grant.connectionOpen || grant.expiresAt <= Date() else { return }
        let reason = grant.connectionOpen ? "grant expired" : "client connection closed"
        logger.warning("restoring override because \(reason, privacy: .public)")
        activeGrant = nil
        _ = restorePendingJournalLocked(operation: "automatic_restore", reason: reason)
    }

    private func restorePendingJournalLocked(operation: String, reason: String) -> NSDictionary {
        do {
            guard var journal = try store.load() else {
                return resultDictionary(ok: true, operation: operation, detail: "no journal; nothing to restore", extra: ["reason": reason])
            }

            journal.state = "restoring"
            journal.updatedAt = Date()
            journal.lastError = nil
            try store.write(journal)

            var errors: [String] = []

            do {
                try PowerControl.setDisableSleep(journal.originalDisableSleep)
                try PowerControl.verifyDisableSleep(journal.originalDisableSleep)
            } catch {
                errors.append(error.localizedDescription)
            }

            if journal.lowPowerModeSetByPhin {
                do {
                    let beforeRestore = try PowerSettingsReader.readCurrent()
                    if let phinBattery = journal.phinBatteryLowPowerMode,
                       let originalBattery = journal.originalBatteryLowPowerMode,
                       beforeRestore.batteryLowPowerMode == phinBattery {
                        _ = try ProcessRunner.run(path: PhinM0Constants.pmsetPath, arguments: ["-b", "lowpowermode", String(originalBattery)])
                    }
                    if let phinAC = journal.phinACLowPowerMode,
                       let originalAC = journal.originalACLowPowerMode,
                       beforeRestore.acLowPowerMode == phinAC {
                        _ = try ProcessRunner.run(path: PhinM0Constants.pmsetPath, arguments: ["-c", "lowpowermode", String(originalAC)])
                    }
                    let afterRestore = try PowerSettingsReader.readCurrent()
                    if let phinBattery = journal.phinBatteryLowPowerMode,
                       let originalBattery = journal.originalBatteryLowPowerMode,
                       beforeRestore.batteryLowPowerMode == phinBattery,
                       afterRestore.batteryLowPowerMode != originalBattery {
                        throw PowerControlError.readbackMismatch(setting: "battery lowpowermode", expected: originalBattery, actual: afterRestore.batteryLowPowerMode)
                    }
                    if let phinAC = journal.phinACLowPowerMode,
                       let originalAC = journal.originalACLowPowerMode,
                       beforeRestore.acLowPowerMode == phinAC,
                       afterRestore.acLowPowerMode != originalAC {
                        throw PowerControlError.readbackMismatch(setting: "AC lowpowermode", expected: originalAC, actual: afterRestore.acLowPowerMode)
                    }
                } catch {
                    errors.append(error.localizedDescription)
                }
            }

            if errors.isEmpty {
                try store.clear()
                let readback = try PowerSettingsReader.readCurrent()
                logger.info("restoration complete: \(reason, privacy: .public)")
                return resultDictionary(
                    ok: true,
                    operation: operation,
                    detail: "settings restored and journal cleared",
                    extra: ["reason": reason, "readback": powerSnapshotDictionary(readback)]
                )
            }

            journal.state = "restore_failed"
            journal.updatedAt = Date()
            journal.lastError = errors.joined(separator: "; ")
            try? store.write(journal)
            logger.error("restoration failed: \(journal.lastError ?? "unknown", privacy: .public)")
            return resultDictionary(
                ok: false,
                operation: operation,
                detail: journal.lastError ?? "restoration failed",
                extra: ["reason": reason, "journal_path": store.journalURL.path]
            )
        } catch {
            logger.error("restore operation failed: \(error.localizedDescription, privacy: .public)")
            return resultDictionary(
                ok: false,
                operation: operation,
                detail: error.localizedDescription,
                extra: ["reason": reason, "journal_path": store.journalURL.path]
            )
        }
    }

    private func validateCaller(connection: NSXPCConnection, operation: String) -> String? {
        guard let caller = CallerContext.make(connection: connection) else {
            return "could not identify the caller or active desktop user"
        }
        guard caller.ownsActiveDesktopSession else {
            return "caller uid \(caller.uid) does not own active desktop session uid \(caller.consoleUID)"
        }
        return nil
    }

    private func validateCallerAndGrant(grantID: String, connection: NSXPCConnection, operation: String) -> String? {
        if let callerFailure = validateCaller(connection: connection, operation: operation) {
            return callerFailure
        }
        guard let grant = activeGrant else { return "no active override grant" }
        guard grant.id.uuidString.lowercased() == grantID.lowercased() else { return "grant id does not belong to this connection's active grant" }
        guard grant.owner == ObjectIdentifier(connection) else { return "grant is bound to a different connection" }
        guard grant.connectionOpen else { return "grant connection is closed" }
        guard grant.expiresAt > Date() else { return "grant expired" }
        return nil
    }

    private func validationFailureIfAny(grantID: String, connection: NSXPCConnection, operation: String) -> NSDictionary? {
        guard let failure = validateCallerAndGrant(grantID: grantID, connection: connection, operation: operation) else { return nil }
        return resultDictionary(ok: false, operation: operation, detail: failure)
    }

    private func callerValidationFailure(connection: NSXPCConnection, operation: String) -> NSDictionary {
        resultDictionary(ok: false, operation: operation, detail: validateCaller(connection: connection, operation: operation) ?? "caller validation failed")
    }

    private func callerValidationFailureOrNil(connection: NSXPCConnection, operation: String) -> NSDictionary? {
        guard let failure = validateCaller(connection: connection, operation: operation) else { return nil }
        return resultDictionary(ok: false, operation: operation, detail: failure)
    }
}

private final class HelperService: NSObject, PhinM0HelperProtocol {
    private let connection: NSXPCConnection

    init(connection: NSXPCConnection) {
        self.connection = connection
        super.init()
    }

    func ping(reply: @escaping (NSDictionary) -> Void) {
        reply(GrantManager.shared.ping(connection: connection))
    }

    func acquireOverride(reply: @escaping (NSDictionary) -> Void) {
        reply(GrantManager.shared.acquire(connection: connection))
    }

    func renewOverride(grantID: String, reply: @escaping (NSDictionary) -> Void) {
        reply(GrantManager.shared.renew(grantID: grantID, connection: connection))
    }

    func releaseOverride(grantID: String, reply: @escaping (NSDictionary) -> Void) {
        reply(GrantManager.shared.release(grantID: grantID, connection: connection))
    }

    func setLowPowerMode(enabled: Bool, grantID: String, reply: @escaping (NSDictionary) -> Void) {
        reply(GrantManager.shared.setLowPowerMode(enabled: enabled, grantID: grantID, connection: connection))
    }

    func helperStatus(reply: @escaping (NSDictionary) -> Void) {
        reply(GrantManager.shared.status(connection: connection))
    }

    func recoverNow(reply: @escaping (NSDictionary) -> Void) {
        reply(GrantManager.shared.recover(connection: connection))
    }

    func connectionClosed() {
        GrantManager.shared.connectionClosed(connection: connection)
    }
}

private final class ListenerDelegate: NSObject, NSXPCListenerDelegate {
    private let lock = NSLock()
    private var services: [ObjectIdentifier: HelperService] = [:]

    func listener(_ listener: NSXPCListener, shouldAcceptNewConnection newConnection: NSXPCConnection) -> Bool {
        newConnection.exportedInterface = NSXPCInterface(with: PhinM0HelperProtocol.self)
        let service = HelperService(connection: newConnection)
        newConnection.exportedObject = service
        newConnection.invalidationHandler = { [weak self, weak service] in
            guard let service else { return }
            service.connectionClosed()
            self?.remove(service)
        }
        newConnection.interruptionHandler = { [weak service] in
            service?.connectionClosed()
        }
        add(service)
        newConnection.resume()
        logger.info("accepted XPC connection")
        return true
    }

    private func add(_ service: HelperService) {
        lock.lock()
        services[ObjectIdentifier(service)] = service
        lock.unlock()
    }

    private func remove(_ service: HelperService) {
        lock.lock()
        services.removeValue(forKey: ObjectIdentifier(service))
        lock.unlock()
    }
}

private func ensureJournalDirectoryExistsAtLaunch() {
    // Creating the root-owned directory is safe; changing power settings is not.
    // Actual restoration is performed immediately afterwards by recoverAtLaunch.
    _ = try? FileManager.default.createDirectory(
        atPath: PhinM0Constants.journalDirectoryPath,
        withIntermediateDirectories: true,
        attributes: [.posixPermissions: NSNumber(value: 0o700)]
    )
}

ensureJournalDirectoryExistsAtLaunch()
let launchRecovery = GrantManager.shared.recoverAtLaunch()
if launchRecovery["ok"] as? Bool == true {
    logger.info("launch recovery complete: \(launchRecovery["detail"] as? String ?? "", privacy: .public)")
} else {
    logger.error("launch recovery failed: \(launchRecovery["detail"] as? String ?? "unknown", privacy: .public)")
}

let listener = NSXPCListener(machServiceName: PhinM0Constants.machServiceName)
listener.setConnectionCodeSigningRequirement(PhinM0Signing.clientRequirement)
private let delegate = ListenerDelegate()
listener.delegate = delegate
GrantManager.shared.startExpiryEnforcement()
listener.resume()
logger.info("helper listening on \(PhinM0Constants.machServiceName, privacy: .public)")
RunLoop.current.run()
