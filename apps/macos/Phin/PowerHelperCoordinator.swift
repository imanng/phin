import Foundation
import ServiceManagement

enum PowerHelperServiceStatus: String, Sendable {
    case notRegistered
    case enabled
    case requiresApproval
    case notFound
    case unknown
}

struct PowerHelperSnapshot: Sendable {
    var serviceStatus: PowerHelperServiceStatus
    var helperVersion: Int?
    var detail: String
    var error: String?
}

struct PowerHelperReconcileResult: Sendable {
    var serviceStatus: PowerHelperServiceStatus
    var helperVersion: Int?
    var detail: String
    var error: String?
    var openedSystemSettings: Bool
    var replacedVersion: Int?
    var replacementRequiredApproval: Bool?
}

actor PowerHelperCoordinator {
    private var service: SMAppService {
        SMAppService.daemon(plistName: PhinPowerHelperConstants.daemonPlistName)
    }

    func snapshot() -> PowerHelperSnapshot {
        let status = currentServiceStatus()
        guard status == .enabled else {
            return PowerHelperSnapshot(
                serviceStatus: status,
                helperVersion: nil,
                detail: detailForServiceStatus(status),
                error: nil
            )
        }
        guard PhinCodeSigning.teamIdentifier() != nil else {
            return PowerHelperSnapshot(
                serviceStatus: status,
                helperVersion: nil,
                detail: "the app is not signed with a team identifier",
                error: "Power helper setup requires a signed build."
            )
        }

        let client = PowerHelperClient()
        defer { client.invalidate() }
        let ping = client.call(operation: "ping") { proxy, done in
            proxy.ping(reply: done)
        }
        guard ping["ok"] as? Bool == true else {
            return PowerHelperSnapshot(
                serviceStatus: status,
                helperVersion: nil,
                detail: "the helper is registered but unreachable",
                error: ping["detail"] as? String ?? "the power helper did not answer"
            )
        }
        return PowerHelperSnapshot(
            serviceStatus: status,
            helperVersion: intValue(ping["helper_version"]),
            detail: "the power helper answered",
            error: nil
        )
    }

    func registerAndReconcile(openSettings: Bool) -> PowerHelperReconcileResult {
        guard PhinCodeSigning.teamIdentifier() != nil else {
            return PowerHelperReconcileResult(
                serviceStatus: currentServiceStatus(),
                helperVersion: nil,
                detail: "the app is not signed with a team identifier",
                error: "Power helper setup requires a signed build.",
                openedSystemSettings: false,
                replacedVersion: nil,
                replacementRequiredApproval: nil
            )
        }

        var openedSettings = false
        var registrationError: String?
        var status = currentServiceStatus()
        if status != .enabled {
            do {
                try service.register()
            } catch {
                registrationError = error.localizedDescription
            }
            status = currentServiceStatus()
        }

        guard status == .enabled else {
            if openSettings {
                openSystemSettings()
                openedSettings = true
            }
            return PowerHelperReconcileResult(
                serviceStatus: status,
                helperVersion: nil,
                detail: detailForServiceStatus(status),
                error: status == .requiresApproval ? nil : registrationError,
                openedSystemSettings: openedSettings,
                replacedVersion: nil,
                replacementRequiredApproval: nil
            )
        }

        return reconcileEnabledHelper(openSettings: openSettings, alreadyOpenedSettings: openedSettings)
    }

    private func reconcileEnabledHelper(openSettings: Bool, alreadyOpenedSettings: Bool) -> PowerHelperReconcileResult {
        var openedSettings = alreadyOpenedSettings
        let client = PowerHelperClient()
        let ping = client.call(operation: "ping") { proxy, done in
            proxy.ping(reply: done)
        }
        guard ping["ok"] as? Bool == true else {
            client.invalidate()
            return PowerHelperReconcileResult(
                serviceStatus: currentServiceStatus(),
                helperVersion: nil,
                detail: "the helper is registered but unreachable",
                error: ping["detail"] as? String ?? "the power helper did not answer",
                openedSystemSettings: openedSettings,
                replacedVersion: nil,
                replacementRequiredApproval: nil
            )
        }

        let helperVersion = intValue(ping["helper_version"])
        guard helperVersion != PhinPowerHelperConstants.helperVersion else {
            client.invalidate()
            return PowerHelperReconcileResult(
                serviceStatus: currentServiceStatus(),
                helperVersion: helperVersion,
                detail: "the power helper is current",
                error: nil,
                openedSystemSettings: openedSettings,
                replacedVersion: nil,
                replacementRequiredApproval: nil
            )
        }

        let recovery = client.call(operation: "recover", timeout: 15) { proxy, done in
            proxy.recoverNow(reply: done)
        }
        client.invalidate()
        guard recovery["ok"] as? Bool == true else {
            return PowerHelperReconcileResult(
                serviceStatus: currentServiceStatus(),
                helperVersion: helperVersion,
                detail: "the old helper could not finish restoration",
                error: recovery["detail"] as? String ?? "restoration failed before helper replacement",
                openedSystemSettings: openedSettings,
                replacedVersion: helperVersion,
                replacementRequiredApproval: nil
            )
        }

        if let error = unregisterSynchronously() {
            return PowerHelperReconcileResult(
                serviceStatus: currentServiceStatus(),
                helperVersion: helperVersion,
                detail: "the old helper restored power settings but could not be unregistered",
                error: error,
                openedSystemSettings: openedSettings,
                replacedVersion: helperVersion,
                replacementRequiredApproval: nil
            )
        }

        let registrationError = registerAfterUnregisterWithRetry()

        let status = currentServiceStatus()
        if status == .requiresApproval, openSettings {
            openSystemSettings()
            openedSettings = true
        }
        guard status == .enabled else {
            return PowerHelperReconcileResult(
                serviceStatus: status,
                helperVersion: helperVersion,
                detail: status == .requiresApproval
                    ? "the replacement helper is waiting for approval"
                    : "the replacement helper registration did not complete",
                error: registrationError,
                openedSystemSettings: openedSettings,
                replacedVersion: helperVersion,
                replacementRequiredApproval: status == .requiresApproval ? true : nil
            )
        }

        let replacementClient = PowerHelperClient()
        defer { replacementClient.invalidate() }
        let replacementPing = replacementClient.call(operation: "ping") { proxy, done in
            proxy.ping(reply: done)
        }
        let replacementVersion = intValue(replacementPing["helper_version"])
        let replacementOK = replacementPing["ok"] as? Bool == true && replacementVersion == PhinPowerHelperConstants.helperVersion
        return PowerHelperReconcileResult(
            serviceStatus: status,
            helperVersion: replacementVersion,
            detail: replacementOK ? "the power helper was replaced" : "the replacement helper did not answer with the expected version",
            error: replacementOK ? nil : (replacementPing["detail"] as? String ?? "replacement helper version mismatch"),
            openedSystemSettings: openedSettings,
            replacedVersion: helperVersion,
            replacementRequiredApproval: false
        )
    }

    private func registerAfterUnregisterWithRetry() -> String? {
        var lastError: String?
        for attempt in 0..<10 {
            do {
                try service.register()
            } catch {
                lastError = error.localizedDescription
            }

            switch currentServiceStatus() {
            case .enabled, .requiresApproval:
                return nil
            case .notRegistered, .notFound, .unknown:
                lastError = lastError ?? "register returned before launchd exposed the replacement service"
                if attempt < 9 {
                    Thread.sleep(forTimeInterval: 0.5)
                }
            }
        }
        return lastError
    }

    private func unregisterSynchronously() -> String? {
        final class ErrorBox: @unchecked Sendable {
            var error: Error?
        }

        let semaphore = DispatchSemaphore(value: 0)
        let errorBox = ErrorBox()
        service.unregister { error in
            errorBox.error = error
            semaphore.signal()
        }
        if semaphore.wait(timeout: .now() + 15) == .timedOut {
            return "timed out waiting for the old helper to unregister"
        }
        return errorBox.error?.localizedDescription
    }

    private func currentServiceStatus() -> PowerHelperServiceStatus {
        switch service.status {
        case .notRegistered:
            .notRegistered
        case .enabled:
            .enabled
        case .requiresApproval:
            .requiresApproval
        case .notFound:
            .notFound
        @unknown default:
            .unknown
        }
    }

    private func detailForServiceStatus(_ status: PowerHelperServiceStatus) -> String {
        switch status {
        case .notRegistered:
            "the power helper is not registered"
        case .enabled:
            "the power helper is enabled"
        case .requiresApproval:
            "the power helper needs approval in System Settings"
        case .notFound:
            "the bundled power helper was not found"
        case .unknown:
            "the power helper status is unknown"
        }
    }

    private func intValue(_ value: Any?) -> Int? {
        (value as? NSNumber)?.intValue
    }

    private func openSystemSettings() {
        DispatchQueue.main.async {
            SMAppService.openSystemSettingsLoginItems()
        }
    }
}
