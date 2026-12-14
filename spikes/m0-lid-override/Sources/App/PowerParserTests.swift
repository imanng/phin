import Foundation

func runPowerParserTests() -> NSDictionary {
    var checks: [[String: Any]] = []

    func check(_ name: String, _ condition: Bool, _ detail: String) {
        checks.append(["name": name, "ok": condition, "detail": detail])
    }

    let macOS27Output = """
    System-wide power settings:
     SleepDisabled\t\t1
    Currently in use:
     sleep                1
     lowpowermode         0
    """
    check(
        "macos27-sleepdisabled-readback",
        PowerSettingsParser.parseDisableSleep(macOS27Output) == 1,
        "macOS 27's SleepDisabled key is parsed as disablesleep=1"
    )

    let legacyOutput = """
    System-wide power settings:
     disablesleep\t\t1
    Currently in use:
     sleep                1
    """
    check(
        "legacy-disablesleep-readback",
        PowerSettingsParser.parseDisableSleep(legacyOutput) == 1,
        "the legacy disablesleep key remains supported"
    )

    let absentOutput = """
    Currently in use:
     sleep                1
    """
    check(
        "absent-means-zero",
        PowerSettingsParser.parseDisableSleep(absentOutput) == 0,
        "an absent key still means the default zero value"
    )

    let ok = checks.allSatisfy { $0["ok"] as? Bool == true }
    return [
        "ok": ok,
        "operation": "test_power_parser",
        "detail": ok ? "power parser tests passed" : "power parser tests failed",
        "checks": checks
    ]
}
