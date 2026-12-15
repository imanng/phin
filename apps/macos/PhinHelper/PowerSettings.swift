import Foundation

struct PowerSettingsSnapshot: Codable, Equatable {
    var disableSleep: Int
    var batteryLowPowerMode: Int?
    var acLowPowerMode: Int?
}

enum PowerSettingsParser {
    static func parseDisableSleep(_ pmsetOutput: String) -> Int {
        for line in pmsetOutput.split(separator: "\n") {
            let parts = line.split(whereSeparator: { $0 == " " || $0 == "\t" })
            if parts.count >= 2 {
                let key = parts[0].lowercased()
                if key == "disablesleep" || key == "sleepdisabled" {
                    return Int(parts[1]) ?? 0
                }
            }
        }
        // pmset omits disablesleep when it is zero on macOS 27.
        return 0
    }

    static func parseCustomLowPowerModes(_ pmsetCustomOutput: String) -> (battery: Int?, ac: Int?) {
        var battery: Int?
        var ac: Int?
        var section: String?

        for rawLine in pmsetCustomOutput.split(separator: "\n") {
            let line = rawLine.trimmingCharacters(in: .whitespaces)
            if line.hasPrefix("Battery Power:") {
                section = "battery"
                continue
            }
            if line.hasPrefix("AC Power:") {
                section = "ac"
                continue
            }
            let parts = line.split(whereSeparator: { $0 == " " || $0 == "\t" })
            guard parts.count >= 2, parts[0] == "lowpowermode" else { continue }
            let value = Int(parts[1])
            if section == "battery" {
                battery = value
            } else if section == "ac" {
                ac = value
            }
        }
        return (battery, ac)
    }
}

struct ProcessResult {
    var terminationStatus: Int32
    var stdout: String
    var stderr: String
}

enum ProcessRunnerError: Error, LocalizedError {
    case nonZeroExit(path: String, status: Int32, stderr: String)

    var errorDescription: String? {
        switch self {
        case let .nonZeroExit(path, status, stderr):
            return "\(path) exited \(status): \(stderr)"
        }
    }
}

enum ProcessRunner {
    static func run(path: String, arguments: [String], requireSuccess: Bool = true) throws -> ProcessResult {
        let process = Process()
        process.executableURL = URL(fileURLWithPath: path)
        process.arguments = arguments

        let stdoutPipe = Pipe()
        let stderrPipe = Pipe()
        process.standardOutput = stdoutPipe
        process.standardError = stderrPipe

        try process.run()
        let stdoutData = stdoutPipe.fileHandleForReading.readDataToEndOfFile()
        let stderrData = stderrPipe.fileHandleForReading.readDataToEndOfFile()
        process.waitUntilExit()

        let result = ProcessResult(
            terminationStatus: process.terminationStatus,
            stdout: String(data: stdoutData, encoding: .utf8) ?? "",
            stderr: String(data: stderrData, encoding: .utf8) ?? ""
        )
        if requireSuccess, result.terminationStatus != 0 {
            throw ProcessRunnerError.nonZeroExit(path: path, status: result.terminationStatus, stderr: result.stderr)
        }
        return result
    }
}

enum PowerSettingsReader {
    static func readCurrent() throws -> PowerSettingsSnapshot {
        let pmsetG = try ProcessRunner.run(path: PhinPowerHelperConstants.pmsetPath, arguments: ["-g"])
        let pmsetCustom = try ProcessRunner.run(path: PhinPowerHelperConstants.pmsetPath, arguments: ["-g", "custom"])
        let lowPowerModes = PowerSettingsParser.parseCustomLowPowerModes(pmsetCustom.stdout)
        return PowerSettingsSnapshot(
            disableSleep: PowerSettingsParser.parseDisableSleep(pmsetG.stdout),
            batteryLowPowerMode: lowPowerModes.battery,
            acLowPowerMode: lowPowerModes.ac
        )
    }
}
