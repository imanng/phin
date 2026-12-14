import Foundation
import ServiceManagement

func jsonNullable<T>(_ value: T?) -> Any {
    if let value { return value }
    return NSNull()
}

func jsonData(_ object: Any) throws -> Data {
    guard JSONSerialization.isValidJSONObject(object) else {
        throw NSError(domain: "PhinM0", code: 1, userInfo: [NSLocalizedDescriptionKey: "object is not valid JSON"])
    }
    return try JSONSerialization.data(withJSONObject: object, options: [.prettyPrinted, .sortedKeys])
}

func printJSON(_ object: Any) {
    do {
        let data = try jsonData(object)
        print(String(data: data, encoding: .utf8) ?? "{}")
    } catch {
        print("{\"ok\":false,\"detail\":\"failed to encode JSON: \(error.localizedDescription)\"}")
    }
}

func errorJSON(operation: String, error: Error) -> NSDictionary {
    [
        "ok": false,
        "operation": operation,
        "detail": error.localizedDescription,
        "at": ISO8601DateFormatter().string(from: Date())
    ]
}

func serviceStatusDetails() -> [String: Any] {
    let service = SMAppService.daemon(plistName: PhinM0Constants.daemonPlistName)
    let status = service.status
    let name: String
    switch status {
    case .notRegistered: name = "notRegistered"
    case .enabled: name = "enabled"
    case .requiresApproval: name = "requiresApproval"
    case .notFound: name = "notFound"
    @unknown default: name = "unknown"
    }
    let embeddedPlist = Bundle.main.bundleURL
        .appendingPathComponent("Contents/Library/LaunchDaemons")
        .appendingPathComponent(PhinM0Constants.daemonPlistName)
    return [
        "status_raw": status.rawValue,
        "status": name,
        "embedded_plist": embeddedPlist.path,
        "embedded_plist_exists": FileManager.default.fileExists(atPath: embeddedPlist.path),
        "bundle_identifier": jsonNullable(Bundle.main.bundleIdentifier),
        "bundle_path": Bundle.main.bundleURL.path
    ]
}

func registerService(openSettings: Bool) -> NSDictionary {
    let service = SMAppService.daemon(plistName: PhinM0Constants.daemonPlistName)
    do {
        try service.register()
        var details = serviceStatusDetails()
        if service.status == .requiresApproval && openSettings {
            SMAppService.openSystemSettingsLoginItems()
            details["opened_system_settings"] = true
        } else {
            details["opened_system_settings"] = false
        }
        details["ok"] = true
        details["operation"] = "register"
        details["detail"] = "register completed; approval may still be required"
        return details as NSDictionary
    } catch {
        return errorJSON(operation: "register", error: error)
    }
}

func unregisterService() -> NSDictionary {
    let service = SMAppService.daemon(plistName: PhinM0Constants.daemonPlistName)
    let semaphore = DispatchSemaphore(value: 0)
    var unregisterError: Error?
    service.unregister { error in
        unregisterError = error
        semaphore.signal()
    }
    if semaphore.wait(timeout: .now() + 10) == .timedOut {
        return [
            "ok": false,
            "operation": "unregister",
            "detail": "timed out waiting for unregister"
        ]
    }
    if let unregisterError {
        return errorJSON(operation: "unregister", error: unregisterError)
    }
    var details = serviceStatusDetails()
    details["ok"] = true
    details["operation"] = "unregister"
    details["detail"] = "unregister completed"
    return details as NSDictionary
}

func withHelperClient(
    operation: String,
    timeout: TimeInterval = 5,
    invoke: (PhinM0HelperProtocol, @escaping (NSDictionary) -> Void) -> Void
) -> NSDictionary {
    let client = HelperClient()
    defer { client.invalidate() }
    return client.call(operation: operation, timeout: timeout, invoke: invoke)
}

func rawPmsetG() -> String {
    guard let result = try? ProcessRunner.run(path: PhinM0Constants.pmsetPath, arguments: ["-g"], requireSuccess: false) else {
        return ""
    }
    return result.stdout
}

func applyReleaseCheck() -> NSDictionary {
    let client = HelperClient()
    defer { client.invalidate() }

    let pmsetBefore = rawPmsetG()
    let acquire = client.call(operation: "acquire") { proxy, done in
        proxy.acquireOverride(reply: done)
    }
    guard acquire["ok"] as? Bool == true, let grantID = acquire["grant_id"] as? String else {
        return [
            "ok": false,
            "operation": "apply_release_check",
            "detail": "acquire failed",
            "acquire": acquire,
            "pmset_g_before": pmsetBefore,
            "pmset_g_after_failed_acquire": rawPmsetG()
        ]
    }

    usleep(500_000)
    let during = client.call(operation: "helper_status") { proxy, done in
        proxy.helperStatus(reply: done)
    }
    let pmsetDuring = rawPmsetG()
    let release = client.call(operation: "release", timeout: 10) { proxy, done in
        proxy.releaseOverride(grantID: grantID, reply: done)
    }
    let pmsetAfter = rawPmsetG()
    let ok = release["ok"] as? Bool == true
    return [
        "ok": ok,
        "operation": "apply_release_check",
        "detail": ok ? "override applied, verified, released, and verified" : "release or restoration failed",
        "grant_id": grantID,
        "acquire": acquire,
        "during": during,
        "release": release,
        "pmset_g_before": pmsetBefore,
        "pmset_g_during": pmsetDuring,
        "pmset_g_after": pmsetAfter
    ]
}

func printUsage() {
    print("""
    PhinM0Spike command

    Service:
      register [--open-settings]   Register the bundled root helper
      unregister                   Unregister the helper
      service-status               Print SMAppService status

    Helper (approval required):
      ping                         Ping the helper over XPC
      acquire                      Apply the lid override and print a grant id
      renew <grant-id>             Renew a grant
      release <grant-id>           Restore settings for a grant
      helper-status                Print helper, journal, and power state
      recover                      Ask helper to finish pending restoration
      set-low-power-mode <grant-id> on|off
                                   Set Low Power Mode through the active grant

    Local checks:
      pmset-read                   Read current pmset values without changing them
      apply-release-check          Apply, verify, release, and verify in one connection
      test-journal                 Exercise the atomic journal implementation
      test-power-parser            Exercise pmset output parsing
      facts                        Print lid, lock, display, power, and battery facts
      screen-lock-status           Read sysadminctl screen-lock status
      observe --duration N --log F Monitor platform facts without changing power settings
      run-closed-lid-test --duration N --log F
                                   Acquire override, renew it, monitor, self-lock on lid close,
                                   and restore at the end; --simulate-lock-confirmation-failure
                                   is a test-only fault injection for the release-on-failure path
      self-lock-probe               Resolve the private self-lock API without calling it
      test-self-lock --really-lock Call the private self-lock API (locks this Mac)
      manual-recovery              Print the manual recovery command
      bundleinfo                   Print bundle and signing constants
    """)
}

func powerReadResult() -> NSDictionary {
    do {
        let snapshot = try PowerSettingsReader.readCurrent()
        let readback: [String: Any] = [
            "disablesleep": snapshot.disableSleep,
            "battery_lowpowermode": jsonNullable(snapshot.batteryLowPowerMode),
            "ac_lowpowermode": jsonNullable(snapshot.acLowPowerMode)
        ]
        return [
            "ok": true,
            "operation": "pmset_read",
            "detail": "power settings read without changes",
            "readback": readback
        ]
    } catch {
        return errorJSON(operation: "pmset_read", error: error)
    }
}

let arguments = CommandLine.arguments
guard arguments.count >= 2 else {
    printUsage()
    exit(2)
}

let command = arguments[1]

switch command {
case "bundleinfo":
    printJSON([
        "ok": true,
        "bundle_identifier": jsonNullable(Bundle.main.bundleIdentifier),
        "expected_bundle_identifier": PhinM0Constants.appBundleID,
        "helper_bundle_identifier": PhinM0Constants.helperBundleID,
        "mach_service": PhinM0Constants.machServiceName,
        "daemon_plist": PhinM0Constants.daemonPlistName,
        "bundle_path": Bundle.main.bundleURL.path,
        "executable_path": jsonNullable(Bundle.main.executableURL?.path)
    ])

case "register":
    printJSON(registerService(openSettings: arguments.contains("--open-settings")))

case "unregister":
    printJSON(unregisterService())

case "service-status":
    var details = serviceStatusDetails()
    details["ok"] = true
    details["operation"] = "service_status"
    printJSON(details)

case "ping":
    printJSON(withHelperClient(operation: "ping") { proxy, done in proxy.ping(reply: done) })

case "acquire":
    printJSON(withHelperClient(operation: "acquire") { proxy, done in proxy.acquireOverride(reply: done) })

case "renew":
    guard arguments.count >= 3 else {
        printJSON(["ok": false, "operation": "renew", "detail": "missing grant id"])
        exit(2)
    }
    printJSON(withHelperClient(operation: "renew") { proxy, done in proxy.renewOverride(grantID: arguments[2], reply: done) })

case "release":
    guard arguments.count >= 3 else {
        printJSON(["ok": false, "operation": "release", "detail": "missing grant id"])
        exit(2)
    }
    printJSON(withHelperClient(operation: "release", timeout: 10) { proxy, done in proxy.releaseOverride(grantID: arguments[2], reply: done) })

case "helper-status":
    printJSON(withHelperClient(operation: "helper_status") { proxy, done in proxy.helperStatus(reply: done) })

case "recover":
    printJSON(withHelperClient(operation: "recover") { proxy, done in proxy.recoverNow(reply: done) })

case "set-low-power-mode":
    guard arguments.count >= 4, let enabled = ["on", "off"].firstIndex(of: arguments[3]).map({ $0 == 0 }) else {
        printJSON(["ok": false, "operation": "set_low_power_mode", "detail": "usage: set-low-power-mode <grant-id> on|off"])
        exit(2)
    }
    printJSON(withHelperClient(operation: "set_low_power_mode") { proxy, done in
        proxy.setLowPowerMode(enabled: enabled, grantID: arguments[2], reply: done)
    })

case "pmset-read":
    printJSON(powerReadResult())

case "test-journal":
    do {
        printJSON(try runJournalTests())
    } catch {
        printJSON(errorJSON(operation: "test_journal", error: error))
        exit(1)
    }

case "test-power-parser":
    printJSON(runPowerParserTests())

case "apply-release-check":
    printJSON(applyReleaseCheck())

case "facts":
    printJSON(currentFactsJSON())

case "screen-lock-status":
    printJSON(screenLockStatusJSON())

case "observe":
    do {
        let code = try runM0Monitor(arguments: Array(arguments.dropFirst(2)), acquireOverride: false, selfLockDefault: false)
        exit(Int32(code))
    } catch {
        printJSON(errorJSON(operation: "observe", error: error))
        exit(2)
    }

case "run-closed-lid-test":
    do {
        let code = try runM0Monitor(arguments: Array(arguments.dropFirst(2)), acquireOverride: true, selfLockDefault: true)
        exit(Int32(code))
    } catch {
        printJSON(errorJSON(operation: "run_closed_lid_test", error: error))
        exit(2)
    }

case "self-lock-probe":
    printJSON(selfLockProbeJSON())

case "test-self-lock":
    guard arguments.contains("--really-lock") else {
        printJSON(["ok": false, "operation": "test_self_lock", "detail": "refusing to lock without --really-lock"])
        exit(2)
    }
    printJSON(lockScreenNowForTest())

case "manual-recovery":
    print("sudo pmset -a disablesleep 0; sudo pmset -b lowpowermode 0; sudo pmset -c lowpowermode 0")

default:
    printUsage()
    exit(2)
}
