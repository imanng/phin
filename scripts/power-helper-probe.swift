import Foundation
import ServiceManagement

setvbuf(stdout, nil, _IOLBF, 0)

func jsonData(_ object: Any) throws -> Data {
    try JSONSerialization.data(withJSONObject: object, options: [.prettyPrinted, .sortedKeys])
}

func printJSON(_ object: Any) {
    do {
        let data = try jsonData(object)
        print(String(data: data, encoding: .utf8) ?? "{}")
    } catch {
        print("{\"ok\":false,\"detail\":\"failed to encode JSON: \(error.localizedDescription)\"}")
    }
}

func printJSONLine(_ object: [String: Any]) {
    guard JSONSerialization.isValidJSONObject(object),
          let data = try? JSONSerialization.data(withJSONObject: object, options: [.sortedKeys]),
          let line = String(data: data, encoding: .utf8) else { return }
    print(line)
}

func nullable<T>(_ value: T?) -> Any {
    value ?? NSNull()
}

func snapshotJSON(_ snapshot: PowerHelperSnapshot) -> [String: Any] {
    [
        "ok": snapshot.error == nil,
        "operation": "coordinator_status",
        "service_status": snapshot.serviceStatus.rawValue,
        "helper_version": nullable(snapshot.helperVersion),
        "detail": snapshot.detail,
        "error": nullable(snapshot.error)
    ]
}

func reconcileJSON(_ result: PowerHelperReconcileResult) -> [String: Any] {
    [
        "ok": result.error == nil,
        "operation": "coordinator_reconcile",
        "service_status": result.serviceStatus.rawValue,
        "helper_version": nullable(result.helperVersion),
        "detail": result.detail,
        "error": nullable(result.error),
        "opened_system_settings": result.openedSystemSettings,
        "replaced_version": nullable(result.replacedVersion),
        "replacement_required_approval": nullable(result.replacementRequiredApproval)
    ]
}

func runCoordinatorStatus() {
    let semaphore = DispatchSemaphore(value: 0)
    Task {
        let snapshot = await PowerHelperCoordinator().snapshot()
        printJSON(snapshotJSON(snapshot))
        semaphore.signal()
    }
    semaphore.wait()
}

func runCoordinatorReconcile(openSettings: Bool) {
    let semaphore = DispatchSemaphore(value: 0)
    Task {
        let result = await PowerHelperCoordinator().registerAndReconcile(openSettings: openSettings)
        printJSON(reconcileJSON(result))
        semaphore.signal()
    }
    semaphore.wait()
}

func withClient(
    operation: String,
    timeout: TimeInterval = 5,
    invoke: (PhinPowerHelperProtocol, @escaping (NSDictionary) -> Void) -> Void
) -> NSDictionary {
    let client = PowerHelperClient()
    defer { client.invalidate() }
    return client.call(operation: operation, timeout: timeout, invoke: invoke)
}

func usage() {
    print("""
    Phin power-helper probe (test harness)

      bundleinfo
      service-unregister
      test-journal
      test-power-parser
      coordinator-status
      coordinator-register [--open-settings]
      ping
      helper-status
      recover
      apply-release-check
      expire-check
      connection-binding-check
      low-power-cycle
      hold [--seconds N]
      sleep-now
    """)
}

let arguments = CommandLine.arguments
guard arguments.count >= 2 else {
    usage()
    exit(2)
}

switch arguments[1] {
case "service-unregister":
    let service = SMAppService.daemon(plistName: PhinPowerHelperConstants.daemonPlistName)
    final class ErrorBox: @unchecked Sendable {
        var errorDescription: String?
    }

    let semaphore = DispatchSemaphore(value: 0)
    let errorBox = ErrorBox()
    service.unregister { error in
        errorBox.errorDescription = error?.localizedDescription
        semaphore.signal()
    }
    if semaphore.wait(timeout: .now() + 15) == .timedOut {
        printJSON(["ok": false, "operation": "service_unregister", "detail": "timed out waiting for unregister"])
        exit(1)
    }
    printJSON([
        "ok": errorBox.errorDescription == nil,
        "operation": "service_unregister",
        "detail": errorBox.errorDescription ?? "unregister completed"
    ])

case "test-journal":
    do {
        printJSON(try runJournalTests())
    } catch {
        printJSON(["ok": false, "operation": "test_journal", "detail": error.localizedDescription])
        exit(1)
    }

case "test-power-parser":
    printJSON(runPowerParserTests())

case "bundleinfo":
    printJSON([
        "ok": true,
        "bundle_path": Bundle.main.bundleURL.path,
        "bundle_identifier": nullable(Bundle.main.bundleIdentifier),
        "executable_path": nullable(Bundle.main.executableURL?.path),
        "embedded_plist_exists": FileManager.default.fileExists(atPath: Bundle.main.bundleURL.appendingPathComponent("Contents/Library/LaunchDaemons/dev.anng.phin.helper.plist").path)
    ])

case "coordinator-status":
    runCoordinatorStatus()

case "coordinator-register":
    runCoordinatorReconcile(openSettings: arguments.contains("--open-settings"))

case "ping":
    printJSON(withClient(operation: "ping") { proxy, done in
        proxy.ping(reply: done)
    })

case "helper-status":
    printJSON(withClient(operation: "helper_status") { proxy, done in
        proxy.helperStatus(reply: done)
    })

case "recover":
    printJSON(withClient(operation: "recover", timeout: 15) { proxy, done in
        proxy.recoverNow(reply: done)
    })

case "apply-release-check":
    let client = PowerHelperClient()
    let acquire = client.call(operation: "acquire") { proxy, done in
        proxy.acquireOverride(reply: done)
    }
    var release: NSDictionary = ["ok": false, "operation": "release", "detail": "acquire failed"]
    var during: NSDictionary = ["ok": false, "operation": "helper_status", "detail": "acquire failed"]
    if acquire["ok"] as? Bool == true, let grantID = acquire["grant_id"] as? String {
        usleep(500_000)
        during = client.call(operation: "helper_status") { proxy, done in
            proxy.helperStatus(reply: done)
        }
        release = client.call(operation: "release", timeout: 10) { proxy, done in
            proxy.releaseOverride(grantID: grantID, reply: done)
        }
    }
    client.invalidate()
    printJSON([
        "ok": release["ok"] as? Bool == true,
        "operation": "apply_release_check",
        "acquire": acquire,
        "during": during,
        "release": release
    ])

case "expire-check":
    let client = PowerHelperClient()
    let acquire = client.call(operation: "acquire") { proxy, done in
        proxy.acquireOverride(reply: done)
    }
    printJSONLine(["event": "acquire", "result": acquire])
    guard acquire["ok"] as? Bool == true else { exit(1) }
    for index in 0...10 {
        Thread.sleep(forTimeInterval: 1)
        let status = client.call(operation: "helper_status") { proxy, done in
            proxy.helperStatus(reply: done)
        }
        printJSONLine(["event": "status", "index": index, "result": status])
    }
    client.invalidate()

case "connection-binding-check":
    let first = PowerHelperClient()
    let second = PowerHelperClient()
    let acquire = first.call(operation: "acquire") { proxy, done in
        proxy.acquireOverride(reply: done)
    }
    var secondRenew: NSDictionary = ["ok": false, "operation": "renew", "detail": "acquire failed"]
    var release: NSDictionary = ["ok": false, "operation": "release", "detail": "acquire failed"]
    if acquire["ok"] as? Bool == true, let grantID = acquire["grant_id"] as? String {
        secondRenew = second.call(operation: "renew") { proxy, done in
            proxy.renewOverride(grantID: grantID, reply: done)
        }
        release = first.call(operation: "release", timeout: 10) { proxy, done in
            proxy.releaseOverride(grantID: grantID, reply: done)
        }
    }
    first.invalidate()
    second.invalidate()
    printJSON([
        "ok": acquire["ok"] as? Bool == true && secondRenew["ok"] as? Bool == false && release["ok"] as? Bool == true,
        "operation": "connection_binding_check",
        "acquire": acquire,
        "second_connection_renew": secondRenew,
        "release": release
    ])

case "low-power-cycle":
    let client = PowerHelperClient()
    let acquire = client.call(operation: "acquire") { proxy, done in
        proxy.acquireOverride(reply: done)
    }
    var output: [String: Any] = [
        "ok": false,
        "operation": "low_power_cycle",
        "acquire": acquire
    ]
    if acquire["ok"] as? Bool == true, let grantID = acquire["grant_id"] as? String {
        let before = client.call(operation: "helper_status") { proxy, done in
            proxy.helperStatus(reply: done)
        }
        let power = before["power"] as? NSDictionary
        let originalBattery = (power?["battery_lowpowermode"] as? NSNumber)?.intValue
        var setResult: NSDictionary = ["ok": false, "operation": "set_battery_low_power_mode", "detail": "original value unavailable"]
        var during: NSDictionary = ["ok": false, "operation": "helper_status", "detail": "set not run"]
        if let originalBattery {
            let target = originalBattery == 1 ? 0 : 1
            setResult = client.call(operation: "set_battery_low_power_mode", timeout: 10) { proxy, done in
                proxy.setBatteryLowPowerMode(enabled: target == 1, grantID: grantID, reply: done)
            }
            during = client.call(operation: "helper_status") { proxy, done in
                proxy.helperStatus(reply: done)
            }
            output["target_battery_lowpowermode"] = target
        }
        let release = client.call(operation: "release", timeout: 10) { proxy, done in
            proxy.releaseOverride(grantID: grantID, reply: done)
        }
        let after = client.call(operation: "helper_status") { proxy, done in
            proxy.helperStatus(reply: done)
        }
        output["before"] = before
        output["set_result"] = setResult
        output["during"] = during
        output["release"] = release
        output["after"] = after
        output["ok"] = setResult["ok"] as? Bool == true && release["ok"] as? Bool == true
    }
    client.invalidate()
    printJSON(output)

case "hold":
    let secondsArgument = arguments.firstIndex(of: "--seconds").flatMap { index in
        arguments.indices.contains(index + 1) ? TimeInterval(arguments[index + 1]) : nil
    }
    let client = PowerHelperClient()
    let acquire = client.call(operation: "acquire") { proxy, done in
        proxy.acquireOverride(reply: done)
    }
    printJSONLine(["event": "acquire", "result": acquire])
    guard acquire["ok"] as? Bool == true, let grantID = acquire["grant_id"] as? String else {
        exit(1)
    }
    let started = Date()
    while true {
        Thread.sleep(forTimeInterval: 4)
        let renew = client.call(operation: "renew") { proxy, done in
            proxy.renewOverride(grantID: grantID, reply: done)
        }
        printJSONLine(["event": "renew", "result": renew])
        if renew["ok"] as? Bool != true {
            client.invalidate()
            exit(1)
        }
        if let secondsArgument, Date().timeIntervalSince(started) >= secondsArgument {
            break
        }
    }
    let release = client.call(operation: "release", timeout: 10) { proxy, done in
        proxy.releaseOverride(grantID: grantID, reply: done)
    }
    printJSONLine(["event": "release", "result": release])
    client.invalidate()
    if release["ok"] as? Bool != true {
        exit(1)
    }

case "sleep-now":
    printJSON(withClient(operation: "sleep_now", timeout: 10) { proxy, done in
        proxy.sleepNow(reply: done)
    })

default:
    usage()
    exit(2)
}
