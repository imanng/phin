import Foundation

enum LidReadinessRequirement: Equatable {
    case untestedMajor(macOSMajor: Int)
    case selfTestNeeded
    case silentCheckNeeded(build: String)
    case ready
}

struct LidSelfTestRecord: Codable, Equatable {
    var macOSMajor: Int
    var macOSBuild: String
    var macOSVersion: String
    var modelIdentifier: String
    var chipName: String
    var passed: Bool
    var failureDetail: String?
    var testedAtUnixSeconds: TimeInterval
    var verifiedBuild: String?
}

struct LidReadinessState: Codable, Equatable {
    var selfTestRecordsByMajor: [String: LidSelfTestRecord]

    init(selfTestRecordsByMajor: [String: LidSelfTestRecord] = [:]) {
        self.selfTestRecordsByMajor = selfTestRecordsByMajor
    }

    mutating func recordSelfTest(
        macOSMajor: Int,
        macOSBuild: String,
        macOSVersion: String,
        modelIdentifier: String,
        chipName: String,
        passed: Bool,
        failureDetail: String?,
        testedAtUnixSeconds: TimeInterval
    ) {
        selfTestRecordsByMajor[String(macOSMajor)] = LidSelfTestRecord(
            macOSMajor: macOSMajor,
            macOSBuild: macOSBuild,
            macOSVersion: macOSVersion,
            modelIdentifier: modelIdentifier,
            chipName: chipName,
            passed: passed,
            failureDetail: failureDetail,
            testedAtUnixSeconds: testedAtUnixSeconds,
            verifiedBuild: passed ? macOSBuild : nil
        )
    }

    mutating func recordSilentCheck(macOSMajor: Int, build: String) {
        let key = String(macOSMajor)
        guard var record = selfTestRecordsByMajor[key], record.passed else { return }
        record.verifiedBuild = build
        selfTestRecordsByMajor[key] = record
    }
}

final class LidReadinessStore {
    static let stateKey = "phin.lidReadiness.v1"

    private let defaults: UserDefaults

    init(defaults: UserDefaults = .standard) {
        self.defaults = defaults
    }

    func load() -> LidReadinessState {
        guard let data = defaults.data(forKey: Self.stateKey),
              let state = try? JSONDecoder().decode(LidReadinessState.self, from: data)
        else {
            return LidReadinessState()
        }
        return state
    }

    func save(_ state: LidReadinessState) {
        guard let data = try? JSONEncoder().encode(state) else { return }
        defaults.set(data, forKey: Self.stateKey)
    }
}

enum LidSelfTestIssueReport {
    static func url(for record: LidSelfTestRecord) -> URL? {
        var components = URLComponents(string: "https://github.com/imanng/phin/issues/new")
        let result = record.passed ? "passed" : "failed"
        let title = "Phin lid-closed self-test \(result) on macOS \(record.macOSMajor)"
        var bodyLines = [
            "## Result",
            "",
            "The lid-closed self-test \(result).",
        ]
        if let failureDetail = record.failureDetail, !failureDetail.isEmpty {
            bodyLines.append("")
            bodyLines.append("Failure: \(failureDetail)")
        }
        bodyLines += [
            "",
            "## Mac",
            "",
            "- Model: \(record.modelIdentifier)",
            "- Chip: \(record.chipName)",
            "- macOS: \(record.macOSVersion) (\(record.macOSBuild))",
            "- Tested at: \(ISO8601DateFormatter().string(from: Date(timeIntervalSince1970: record.testedAtUnixSeconds)))",
        ]
        components?.queryItems = [
            URLQueryItem(name: "title", value: title),
            URLQueryItem(name: "body", value: bodyLines.joined(separator: "\n")),
        ]
        return components?.url
    }
}

enum LidReadinessPolicy {
    static let testedMacOSMajorVersions: Set<Int> = [27]

    static func requirement(
        currentMajor: Int,
        currentBuild: String,
        state: LidReadinessState,
        testedMajors: Set<Int> = testedMacOSMajorVersions
    ) -> LidReadinessRequirement {
        guard testedMajors.contains(currentMajor) else {
            return .untestedMajor(macOSMajor: currentMajor)
        }
        guard let record = state.selfTestRecordsByMajor[String(currentMajor)], record.passed else {
            return .selfTestNeeded
        }
        if record.verifiedBuild == currentBuild {
            return .ready
        }
        return .silentCheckNeeded(build: currentBuild)
    }
}

enum LidSelfTestFailure: Equatable, Error {
    case acquireFailed(String)
    case macSlept
    case reopenedTooSoon
    case lockUnavailable
    case screenUnlocked
    case overrideLost(String)
    case restorationFailed(String)

    var detail: String {
        switch self {
        case .acquireFailed(let detail):
            "Phin couldn't apply the lid-closed override: \(detail)"
        case .macSlept:
            "Your Mac went to sleep during the test."
        case .reopenedTooSoon:
            "The lid was reopened before about 30 seconds had passed."
        case .lockUnavailable:
            "Phin couldn't lock the screen."
        case .screenUnlocked:
            "The screen wasn't locked when the lid reopened."
        case .overrideLost(let detail):
            "The lid-closed override didn't stay active during the test: \(detail)"
        case .restorationFailed(let detail):
            "Phin couldn't confirm that the original settings were restored: \(detail)"
        }
    }
}

enum LidSelfTestStage: Equatable {
    case idle
    case acquiringOverride
    case waitingForLidClose
    case waitingForReopen
    case releasingOverride
    case passed
    case failed(LidSelfTestFailure)
}

struct LidSelfTestReopenFacts: Equatable {
    let screenLocked: Bool
    let closedContinuousSeconds: TimeInterval
    let closedAbsoluteSeconds: TimeInterval
    let systemSleepDetected: Bool
}

enum LidSelfTestEvent: Equatable {
    case start
    case overrideAcquired
    case overrideFailed(String)
    case overrideLost(String)
    case lidClosed
    case lockConfirmed
    case lockFailed
    case lidOpened(LidSelfTestReopenFacts)
    case systemSleepDetected
    case overrideReleased
    case overrideReleaseFailed(String)
    case cancel
}

enum LidSelfTestEffect: Equatable {
    case acquireOverride
    case lockScreen
    case releaseOverride
}

struct LidSelfTestMachine {
    static let minimumClosedSeconds: TimeInterval = 25
    static let maximumClockDivergenceSeconds: TimeInterval = 2

    private(set) var stage: LidSelfTestStage = .idle
    private var pendingPassAfterReopen = false
    private var pendingFailureAfterReopen: LidSelfTestFailure?
    private var lockAttemptFailed = false
    private var sleepDetectedWhileClosed = false

    private var stageIsFailed: Bool {
        if case .failed = stage { return true }
        return false
    }

    mutating func handle(_ event: LidSelfTestEvent) -> [LidSelfTestEffect] {
        switch event {
        case .start:
            guard stage == .idle || stage == .passed || stageIsFailed else { return [] }
            stage = .acquiringOverride
            pendingPassAfterReopen = false
            pendingFailureAfterReopen = nil
            lockAttemptFailed = false
            sleepDetectedWhileClosed = false
            return [.acquireOverride]
        case .overrideAcquired:
            guard stage == .acquiringOverride else { return [] }
            stage = .waitingForLidClose
            return []
        case .overrideFailed(let detail):
            guard stage == .acquiringOverride else { return [] }
            stage = .failed(.acquireFailed(detail))
            return []
        case .overrideLost(let detail):
            guard stage == .waitingForLidClose || stage == .waitingForReopen else { return [] }
            pendingPassAfterReopen = false
            pendingFailureAfterReopen = .overrideLost(detail)
            stage = .releasingOverride
            return [.releaseOverride]
        case .lidClosed:
            guard stage == .waitingForLidClose else { return [] }
            lockAttemptFailed = false
            sleepDetectedWhileClosed = false
            stage = .waitingForReopen
            return [.lockScreen]
        case .lockFailed:
            guard stage == .waitingForReopen else { return [] }
            lockAttemptFailed = true
            return []
        case .systemSleepDetected:
            guard stage == .waitingForReopen else { return [] }
            sleepDetectedWhileClosed = true
            return []
        case .lidOpened(let facts):
            guard stage == .waitingForReopen else { return [] }
            let clockDivergence = facts.closedContinuousSeconds - facts.closedAbsoluteSeconds
            let slept = facts.systemSleepDetected || sleepDetectedWhileClosed ||
                clockDivergence > Self.maximumClockDivergenceSeconds
            var failure: LidSelfTestFailure?
            if slept {
                failure = .macSlept
            } else if facts.closedContinuousSeconds < Self.minimumClosedSeconds {
                failure = .reopenedTooSoon
            } else if lockAttemptFailed {
                failure = .lockUnavailable
            } else if !facts.screenLocked {
                failure = .screenUnlocked
            }
            pendingPassAfterReopen = failure == nil
            pendingFailureAfterReopen = failure
            stage = .releasingOverride
            return [.releaseOverride]
        case .overrideReleased:
            guard stage == .releasingOverride else { return [] }
            if pendingPassAfterReopen {
                stage = .passed
            } else {
                stage = .failed(pendingFailureAfterReopen ?? .macSlept)
            }
            return []
        case .overrideReleaseFailed(let detail):
            guard stage == .releasingOverride else { return [] }
            stage = .failed(.restorationFailed(detail))
            return []
        case .cancel:
            let shouldRelease = switch stage {
            case .acquiringOverride, .waitingForLidClose, .waitingForReopen, .releasingOverride:
                true
            case .idle, .passed, .failed:
                false
            }
            stage = .idle
            pendingPassAfterReopen = false
            pendingFailureAfterReopen = nil
            lockAttemptFailed = false
            sleepDetectedWhileClosed = false
            return shouldRelease ? [.releaseOverride] : []
        case .lockConfirmed:
            return []
        }
    }
}
