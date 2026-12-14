import Foundation

enum PowerControlError: Error, LocalizedError {
    case readbackMismatch(setting: String, expected: Int, actual: Int?)
    case missingJournal
    case invalidState(String)

    var errorDescription: String? {
        switch self {
        case let .readbackMismatch(setting, expected, actual):
            return "\(setting) readback expected \(expected), got \(actual.map(String.init) ?? "missing")"
        case .missingJournal:
            return "no restoration journal exists"
        case let .invalidState(detail):
            return detail
        }
    }
}

enum PowerControl {
    static func setDisableSleep(_ value: Int) throws {
        _ = try ProcessRunner.run(path: PhinM0Constants.pmsetPath, arguments: ["-a", "disablesleep", String(value)])
    }

    static func setLowPowerMode(battery: Int, ac: Int) throws {
        _ = try ProcessRunner.run(path: PhinM0Constants.pmsetPath, arguments: ["-b", "lowpowermode", String(battery)])
        _ = try ProcessRunner.run(path: PhinM0Constants.pmsetPath, arguments: ["-c", "lowpowermode", String(ac)])
    }

    static func verifyDisableSleep(_ expected: Int) throws {
        let actual = try PowerSettingsReader.readCurrent().disableSleep
        guard actual == expected else {
            throw PowerControlError.readbackMismatch(setting: "disablesleep", expected: expected, actual: actual)
        }
    }

    static func verifyLowPowerModes(battery: Int?, ac: Int?) throws {
        let actual = try PowerSettingsReader.readCurrent()
        if let battery {
            guard actual.batteryLowPowerMode == battery else {
                throw PowerControlError.readbackMismatch(setting: "battery lowpowermode", expected: battery, actual: actual.batteryLowPowerMode)
            }
        }
        if let ac {
            guard actual.acLowPowerMode == ac else {
                throw PowerControlError.readbackMismatch(setting: "AC lowpowermode", expected: ac, actual: actual.acLowPowerMode)
            }
        }
    }
}
