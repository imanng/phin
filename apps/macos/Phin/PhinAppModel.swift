import AppKit
import Foundation

enum PhinDurationChoice: String, CaseIterable, Identifiable {
    case thirtyMinutes = "30m"
    case oneHour = "1h"
    case twoHours = "2h"
    case noTimer = "none"

    var id: String { rawValue }

    var seconds: UInt64? {
        switch self {
        case .thirtyMinutes:
            1_800
        case .oneHour:
            3_600
        case .twoHours:
            7_200
        case .noTimer:
            nil
        }
    }
}

enum PhinEndActionPreference: String, CaseIterable, Identifiable {
    case sleepAsUsual
    case lockScreen
    case sleepNow

    var id: String { rawValue }

    var bridgeValue: EndAction {
        switch self {
        case .sleepAsUsual:
            .sleepAsUsual
        case .lockScreen:
            .lockScreen
        case .sleepNow:
            .sleepNow
        }
    }
}

enum PhinGeneralCapChoice: String, CaseIterable, Identifiable {
    case fourHours = "4h"
    case eightHours = "8h"
    case twelveHours = "12h"
    case twentyFourHours = "24h"
    case noLimit = "none"

    var id: String { rawValue }

    var seconds: UInt64? {
        switch self {
        case .fourHours:
            14_400
        case .eightHours:
            28_800
        case .twelveHours:
            43_200
        case .twentyFourHours:
            86_400
        case .noLimit:
            nil
        }
    }
}

enum PhinLidClosedBatteryCapChoice: String, CaseIterable, Identifiable {
    case oneHour = "1h"
    case twoHours = "2h"
    case fourHours = "4h"

    var id: String { rawValue }

    var seconds: UInt64 {
        switch self {
        case .oneHour:
            3_600
        case .twoHours:
            7_200
        case .fourHours:
            14_400
        }
    }
}

enum PhinHeatLimitChoice: String, CaseIterable, Identifiable {
    case warm = "fair"
    case hot = "serious"
    case veryHot = "critical"

    var id: String { rawValue }

    var bridgeValue: ThermalState {
        switch self {
        case .warm:
            .fair
        case .hot:
            .serious
        case .veryHot:
            .critical
        }
    }
}

@MainActor
final class PhinAppModel: ObservableObject {
    @Published private(set) var snapshot: EngineSnapshot
    @Published private(set) var continuousNowMs: UInt64
    @Published var showingLidClosedSetup = false
    @Published private(set) var powerHelperServiceStatus: PowerHelperServiceStatus = .notRegistered
    @Published private(set) var powerHelperVersion: Int?
    @Published private(set) var powerHelperDetail: String?
    @Published private(set) var powerHelperError: String?
    @Published private(set) var powerHelperBusy = false
    @Published private(set) var powerHelperReplacementRequiredApproval: Bool?
    @Published private(set) var lidSelfTestStage: LidSelfTestStage = .idle
    @Published private(set) var lidReadinessRequirement: LidReadinessRequirement = .selfTestNeeded
    @Published private(set) var silentPostUpdateCheckInProgress = false
    @Published private(set) var silentPostUpdateCheckFailureDetail: String?

    private let engine: PhinEngineBridge
    private let lidReadinessStore = LidReadinessStore()
    private var lidSelfTestMachine = LidSelfTestMachine()
    private var selfTestClosedContinuousMs: UInt64?
    private var selfTestClosedAbsoluteMs: UInt64?
    private var selfTestObservedSleep = false
    private var selfTestCompletionRecorded = false
    private var selfTestLockCheckGeneration = 0
    private var silentPostUpdateCheckAttemptedBuilds = Set<String>()
    private let powerHelperCoordinator = PowerHelperCoordinator()
    private let powerOverrideGrantController = PowerOverrideGrantController()
    private var timer: Timer?
    private var factMonitor: PlatformFactMonitor?
    private var lastContinuousClockMs: UInt64?
    private var lastAbsoluteClockMs: UInt64?
    private var lastBatteryTemperatureSampleContinuousMs: UInt64?
    #if DEBUG
    private var lastDebugFactsSignature: String?
    #endif

    init(engine: PhinEngineBridge = PhinEngineBridge()) {
        self.engine = engine
        let initialContinuousNowMs = ContinuousClock.nowMilliseconds()
        continuousNowMs = initialContinuousNowMs
        lastContinuousClockMs = initialContinuousNowMs
        lastAbsoluteClockMs = AbsoluteClock.nowMilliseconds()
        snapshot = engine.snapshot()
        powerOverrideGrantController.onRenewalFailure = { [weak self] detail in
            Task { @MainActor in
                self?.powerOverrideRenewalFailed(detail)
            }
        }
        configureEngineSettings()
        publishPlatformFacts()
        execute(engine.restoreSavedState(at: currentEngineTime()))
        startSocketServer()
        factMonitor = PlatformFactMonitor(
            onFactsChanged: { [weak self] in
                self?.publishPlatformFacts()
            },
            onSystemSleep: { [weak self] in
                self?.systemSleepOccurred()
            }
        )
        factMonitor?.start()
        startTimer()
        startDebugSessionIfRequested()
        reconcilePowerHelperInBackground()
    }

    func showLidClosedSetup() {
        showingLidClosedSetup = true
        SafetyNotifications.requestPermission()
        refreshPowerHelperStatus()
    }

    func dismissLidClosedSetup() {
        if lidSelfTestStage != .idle {
            cancelLidSelfTest()
        }
        showingLidClosedSetup = false
    }

    func continueToPowerHelperApproval() {
        guard !powerHelperBusy else { return }
        powerHelperBusy = true
        Task { [weak self] in
            guard let self else { return }
            let result = await powerHelperCoordinator.registerAndReconcile(openSettings: true)
            applyPowerHelperResult(result)
        }
    }

    func refreshPowerHelperStatus() {
        Task { [weak self] in
            guard let self else { return }
            let snapshot = await powerHelperCoordinator.snapshot()
            applyPowerHelperSnapshot(snapshot)
        }
    }

    private func reconcilePowerHelperInBackground() {
        Task { [weak self] in
            guard let self else { return }
            let helperSnapshot = await powerHelperCoordinator.snapshot()
            guard helperSnapshot.serviceStatus == .enabled else {
                applyPowerHelperSnapshot(helperSnapshot)
                return
            }
            let result = await powerHelperCoordinator.registerAndReconcile(openSettings: false)
            applyPowerHelperResult(result)
        }
    }

    private func applyPowerHelperSnapshot(_ helperSnapshot: PowerHelperSnapshot) {
        powerHelperServiceStatus = helperSnapshot.serviceStatus
        powerHelperVersion = helperSnapshot.helperVersion
        powerHelperDetail = helperSnapshot.detail
        powerHelperError = helperSnapshot.error
        publishPlatformFacts()
    }

    private func applyPowerHelperResult(_ result: PowerHelperReconcileResult) {
        powerHelperBusy = false
        powerHelperServiceStatus = result.serviceStatus
        powerHelperVersion = result.helperVersion
        powerHelperDetail = result.detail
        powerHelperError = result.error
        powerHelperReplacementRequiredApproval = result.replacementRequiredApproval
        publishPlatformFacts()
    }

    private func powerOverrideRenewalFailed(_ detail: String) {
        powerHelperError = detail
        if lidSelfTestMachine.stage == .waitingForLidClose || lidSelfTestMachine.stage == .waitingForReopen {
            handleSelfTestEvent(.overrideLost(detail))
        }
        publishPlatformFacts()
    }

    var lidSelfTestIsActive: Bool {
        switch lidSelfTestStage {
        case .acquiringOverride, .waitingForLidClose, .waitingForReopen, .releasingOverride:
            true
        case .idle, .passed, .failed:
            false
        }
    }

    var lidSelfTestIsBlockedByExternalDisplay: Bool {
        snapshot.externalDisplayConnected == true
    }

    var canStartLidSelfTest: Bool {
        guard case .selfTestNeeded = lidReadinessRequirement else { return false }
        return powerHelperIsReadyForOverride &&
            !snapshot.lidOverrideActive &&
            !silentPostUpdateCheckInProgress &&
            !lidSelfTestIsActive &&
            !lidSelfTestIsBlockedByExternalDisplay
    }

    var latestLidSelfTestRecord: LidSelfTestRecord? {
        lidReadinessStore.load().selfTestRecordsByMajor[String(SystemFacts.macOSMajorVersion())]
    }

    func startLidSelfTest() {
        guard canStartLidSelfTest else { return }
        selfTestClosedContinuousMs = nil
        selfTestClosedAbsoluteMs = nil
        selfTestObservedSleep = false
        selfTestCompletionRecorded = false
        selfTestLockCheckGeneration += 1
        handleSelfTestEvent(.start)
    }

    func cancelLidSelfTest() {
        handleSelfTestEvent(.cancel)
    }

    func shareLidSelfTestResult() {
        guard let record = latestLidSelfTestRecord,
              let url = LidSelfTestIssueReport.url(for: record)
        else {
            return
        }
        NSWorkspace.shared.open(url)
    }

    private func handleSelfTestEvent(_ event: LidSelfTestEvent) {
        let effects = lidSelfTestMachine.handle(event)
        lidSelfTestStage = lidSelfTestMachine.stage
        recordCompletedSelfTestIfNeeded()
        executeSelfTestEffects(effects)
    }

    private func recordCompletedSelfTestIfNeeded() {
        guard !selfTestCompletionRecorded else { return }
        let passed: Bool
        let failureDetail: String?
        switch lidSelfTestMachine.stage {
        case .passed:
            passed = true
            failureDetail = nil
        case .failed(let failure):
            passed = false
            failureDetail = failure.detail
        case .idle, .acquiringOverride, .waitingForLidClose, .waitingForReopen, .releasingOverride:
            return
        }
        selfTestCompletionRecorded = true
        var state = lidReadinessStore.load()
        state.recordSelfTest(
            macOSMajor: SystemFacts.macOSMajorVersion(),
            macOSBuild: SystemFacts.macOSBuildVersion(),
            macOSVersion: SystemFacts.macOSVersionString(),
            modelIdentifier: SystemFacts.macModelIdentifier(),
            chipName: SystemFacts.chipName(),
            passed: passed,
            failureDetail: failureDetail,
            testedAtUnixSeconds: Date().timeIntervalSince1970
        )
        lidReadinessStore.save(state)
        publishPlatformFacts()
    }

    private func executeSelfTestEffects(_ effects: [LidSelfTestEffect]) {
        for effect in effects {
            switch effect {
            case .acquireOverride:
                powerOverrideGrantController.acquire { [weak self] result in
                    let succeeded = result["ok"] as? Bool == true
                    let detail = result["detail"] as? String ?? "the helper couldn't apply the lid override"
                    Task { @MainActor [weak self] in
                        guard let self else { return }
                        if succeeded {
                            powerHelperError = nil
                            handleSelfTestEvent(.overrideAcquired)
                        } else {
                            powerHelperError = detail
                            handleSelfTestEvent(.overrideFailed(detail))
                        }
                    }
                }
            case .lockScreen:
                selfTestLockCheckGeneration += 1
                let generation = selfTestLockCheckGeneration
                guard ScreenActions.lockScreen() else {
                    handleSelfTestEvent(.lockFailed)
                    continue
                }
                Task { @MainActor [weak self] in
                    guard let self else { return }
                    for _ in 0..<12 {
                        guard generation == selfTestLockCheckGeneration,
                              lidSelfTestMachine.stage == .waitingForReopen
                        else {
                            return
                        }
                        if ScreenActions.screenIsLocked() {
                            handleSelfTestEvent(.lockConfirmed)
                            return
                        }
                        try? await Task.sleep(nanoseconds: 250_000_000)
                    }
                    guard generation == selfTestLockCheckGeneration,
                          lidSelfTestMachine.stage == .waitingForReopen
                    else {
                        return
                    }
                    handleSelfTestEvent(.lockFailed)
                }
            case .releaseOverride:
                powerOverrideGrantController.release { [weak self] result in
                    let succeeded = result["ok"] as? Bool == true
                    let detail = result["detail"] as? String ?? "the helper couldn't release the lid override"
                    Task { @MainActor [weak self] in
                        guard let self else { return }
                        if succeeded {
                            handleSelfTestEvent(.overrideReleased)
                        } else {
                            powerHelperError = detail
                            handleSelfTestEvent(.overrideReleaseFailed(detail))
                        }
                    }
                }
            }
        }
    }

    private func handleSelfTestLidReading(_ lidClosed: Bool?) {
        switch lidSelfTestMachine.stage {
        case .waitingForLidClose:
            guard lidClosed == true else { return }
            selfTestClosedContinuousMs = ContinuousClock.nowMilliseconds()
            selfTestClosedAbsoluteMs = AbsoluteClock.nowMilliseconds()
            selfTestObservedSleep = false
            handleSelfTestEvent(.lidClosed)
        case .waitingForReopen:
            guard lidClosed == false,
                  let closedContinuousMs = selfTestClosedContinuousMs,
                  let closedAbsoluteMs = selfTestClosedAbsoluteMs
            else {
                return
            }
            let continuousSeconds = Double(ContinuousClock.nowMilliseconds() - closedContinuousMs) / 1_000
            let absoluteSeconds = Double(AbsoluteClock.nowMilliseconds() - closedAbsoluteMs) / 1_000
            selfTestClosedContinuousMs = nil
            selfTestClosedAbsoluteMs = nil
            handleSelfTestEvent(.lidOpened(LidSelfTestReopenFacts(
                screenLocked: ScreenActions.screenIsLocked(),
                closedContinuousSeconds: continuousSeconds,
                closedAbsoluteSeconds: absoluteSeconds,
                systemSleepDetected: selfTestObservedSleep
            )))
        case .idle, .acquiringOverride, .releasingOverride, .passed, .failed:
            return
        }
    }

    func startDefaultSession() {
        startSession(durationSeconds: debugAdjustedDefaultSeconds)
    }

    func startSession(_ choice: PhinDurationChoice) {
        startSession(durationSeconds: choice.seconds)
    }

    func extendThirtyMinutes() {
        execute(engine.extendUserSession(seconds: 1_800, at: currentEngineTime()))
    }

    func stopAllSessions() {
        execute(engine.stopAllSessions(at: currentEngineTime()))
    }

    func resumeAutomaticRequests() {
        execute(engine.resumeAutomaticRequests(at: currentEngineTime()))
    }

    func systemSleepOccurred() {
        selfTestObservedSleep = true
        handleSelfTestEvent(.systemSleepDetected)
        let at = currentEngineTime()
        lastContinuousClockMs = at.continuousMs
        lastAbsoluteClockMs = AbsoluteClock.nowMilliseconds()
        execute(engine.systemSleepOccurred(at: at, liveProcesses: []))
    }

    func setEndActionPreference(_ preference: PhinEndActionPreference) {
        engine.setEndAction(action: preference.bridgeValue)
        execute([])
    }

    func setGeneralCapPreference(_ preference: PhinGeneralCapChoice) {
        execute(engine.setGeneralCap(seconds: preference.seconds, at: currentEngineTime()))
    }

    func setKeepScreenOnPreference(_ enabled: Bool) {
        execute(engine.setKeepScreenOn(enabled: enabled, at: currentEngineTime()))
    }

    func setLidOpenBatteryFloorPreference(_ percent: Int) {
        execute(engine.setLidOpenBatteryFloorPercent(percent: UInt8(percent), at: currentEngineTime()))
    }

    func setLidOpenHeatLimitPreference(_ preference: PhinHeatLimitChoice) {
        execute(engine.setLidOpenHeatLimit(limit: preference.bridgeValue, at: currentEngineTime()))
    }

    func setBatteryTemperatureLimitPreference(_ celsius: Int) {
        execute(engine.setBatteryTemperatureLimitHundredthsCelsius(
            hundredthsCelsius: Int32(celsius * 100),
            at: currentEngineTime()
        ))
    }

    func setKeepAwakeWithLidClosedPreference(_ enabled: Bool) {
        execute(engine.setKeepAwakeWithLidClosed(enabled: enabled, at: currentEngineTime()))
    }

    func setTurnOffScreenAndLockPreference(_ enabled: Bool) {
        engine.setTurnOffScreenAndLock(enabled: enabled)
        execute([])
    }

    func setLidClosedOnlyWhenPluggedInPreference(_ enabled: Bool) {
        execute(engine.setLidClosedOnlyWhenPluggedIn(enabled: enabled, at: currentEngineTime()))
    }

    func setLidClosedBatteryFloorPreference(_ percent: Int) {
        execute(engine.setLidClosedBatteryFloorPercent(percent: UInt8(percent), at: currentEngineTime()))
    }

    func setLidClosedHeatLimitPreference(_ preference: PhinHeatLimitChoice) {
        execute(engine.setLidClosedHeatLimit(limit: preference.bridgeValue, at: currentEngineTime()))
    }

    func setLidClosedBatteryCapPreference(_ preference: PhinLidClosedBatteryCapChoice) {
        execute(engine.setLidClosedOnBatteryCap(seconds: preference.seconds, at: currentEngineTime()))
    }

    func setUseLowPowerModeOnBatteryPreference(_ enabled: Bool) {
        execute(engine.setUseLowPowerModeOnBattery(enabled: enabled, at: currentEngineTime()))
    }

    func setLetAgentsUseLidClosedPreference(_ enabled: Bool) {
        execute(engine.setLetAgentsUseLidClosed(enabled: enabled, at: currentEngineTime()))
    }

    func refreshDebugFacts() {
        publishPlatformFacts()
        let at = currentEngineTime()
        lastBatteryTemperatureSampleContinuousMs = nil
        var effects: [EngineEffect] = []
        sampleBatteryTemperatureIfNeeded(at: at, effects: &effects)
        execute(effects)
    }

    func tick() {
        let at = currentEngineTime()
        let absoluteNowMs = AbsoluteClock.nowMilliseconds()
        if let lastContinuousClockMs,
           let lastAbsoluteClockMs,
           at.continuousMs > lastContinuousClockMs,
           absoluteNowMs > lastAbsoluteClockMs {
            let continuousElapsedMs = at.continuousMs - lastContinuousClockMs
            let absoluteElapsedMs = absoluteNowMs - lastAbsoluteClockMs
            if continuousElapsedMs > absoluteElapsedMs + 1_500 {
                systemSleepOccurred()
                return
            }
        }
        var effects: [EngineEffect] = []

        let lidClosed = SystemFacts.lidClosed()
        handleSelfTestLidReading(lidClosed)
        effects.append(contentsOf: engine.lidReadingChanged(closed: lidClosed, at: at))
        effects.append(contentsOf: engine.externalDisplayChanged(
            connected: SystemFacts.externalDisplayConnected(),
            at: at
        ))

        #if DEBUG
        let debugSignature = debugFactsSignature()
        if debugSignature != lastDebugFactsSignature {
            lastDebugFactsSignature = debugSignature
            effects.append(contentsOf: platformFactEffects(at: at))
            lastBatteryTemperatureSampleContinuousMs = nil
        }
        #endif

        sampleBatteryTemperatureIfNeeded(at: at, effects: &effects)

        continuousNowMs = at.continuousMs
        lastContinuousClockMs = at.continuousMs
        lastAbsoluteClockMs = absoluteNowMs
        effects.append(contentsOf: engine.tick(at: at))
        execute(effects)
    }

    var canExtendUserSession: Bool {
        snapshot.sessions.contains { $0.owner == .user && $0.endsAtContinuousMs != nil }
    }

    var menuBarCountdownText: String? {
        switch snapshot.lifecycle {
        case .idle:
            return nil
        case .grace:
            guard let end = snapshot.graceEndsAtContinuousMs else { return nil }
            return Self.pillTimeText(remainingSeconds: remainingSeconds(until: end))
        case .starting, .active, .warning:
            if let stopping = snapshot.stopping {
                return Self.pillTimeText(remainingSeconds: stopping.inSeconds)
            }
            if snapshot.sessions.contains(where: { $0.endsAtContinuousMs == nil }) {
                return "∞"
            }
            guard let end = latestEffectiveContinuousEnd() else { return nil }
            return Self.pillTimeText(remainingSeconds: remainingSeconds(until: end))
        }
    }

    var menuBarFillLevel: Int {
        switch snapshot.lifecycle {
        case .idle:
            return 0
        case .grace:
            return 5
        case .starting, .active, .warning:
            if snapshot.sessions.contains(where: { $0.endsAtContinuousMs == nil }) {
                return 3
            }
            guard let session = snapshot.sessions
                .filter({ $0.endsAtContinuousMs != nil })
                .max(by: { ($0.endsAtContinuousMs ?? 0) < ($1.endsAtContinuousMs ?? 0) }),
                let sessionEnd = session.endsAtContinuousMs
            else {
                return 0
            }
            let end = snapshot.capEndsAtContinuousMs.map { min(sessionEnd, $0) } ?? sessionEnd
            let start = session.startedAtContinuousMs
            guard end > start else { return 4 }
            let elapsed = continuousNowMs > start ? min(continuousNowMs - start, end - start) : 0
            let fraction = Double(elapsed) / Double(end - start)
            return min(Int(fraction * 5), 4)
        }
    }

    var showsMenuBarDrop: Bool {
        snapshot.lifecycle != .idle && snapshot.lifecycle != .grace && menuBarFillLevel <= 3
    }

    var menuBarPillIsWarning: Bool {
        snapshot.lifecycle == .warning
    }

    var isBrewing: Bool {
        snapshot.lifecycle != .idle
    }

    var menuBarAccessibilityText: String {
        guard snapshot.lifecycle != .idle else {
            return String(localized: "menu.bar_accessibility.off")
        }
        if let stopping = snapshot.stopping,
           let duration = spokenDuration(seconds: stopping.inSeconds) {
            return String(format: String(localized: "menu.bar_accessibility.time_left"), duration)
        }
        if menuBarCountdownText == "∞" {
            if let capEndsAtUnixMs = snapshot.capEndsAtUnixMs {
                return String(format: String(localized: "menu.bar_accessibility.latest"), clockTime(unixMs: capEndsAtUnixMs))
            }
            return String(localized: "menu.bar_accessibility.untimed")
        }
        if menuBarCountdownText != nil,
           let end = snapshot.lifecycle == .grace ? snapshot.graceEndsAtContinuousMs : latestEffectiveContinuousEnd(),
           let duration = spokenDuration(seconds: remainingSeconds(until: end)) {
            return String(format: String(localized: "menu.bar_accessibility.time_left"), duration)
        }
        return String(localized: "menu.bar_accessibility.awake")
    }

    var startBlockerText: String? {
        guard let blocker = snapshot.startBlocker else { return nil }
        return switch blocker.reason {
        case .batteryFloor:
            String(format: String(localized: "menu.start_blocked.battery"), lidOpenBatteryFloorPercent)
        case .heat:
            String(localized: "menu.start_blocked.heat")
        case .batteryTemp:
            String(localized: "menu.start_blocked.battery_temp")
        case .timer, .userStop, .maxTime, .powerLost, .lockFailed, .macSleep:
            nil
        }
    }

    var stoppedSafetyText: String? {
        guard snapshot.lifecycle == .idle, let lastStop = snapshot.lastStop else { return nil }
        let reasonText: String? = switch lastStop.reason {
        case .batteryFloor:
            String(localized: "menu.stop_reason.battery")
        case .heat:
            String(localized: "menu.stop_reason.heat")
        case .batteryTemp:
            String(localized: "menu.stop_reason.battery_temp")
        case .macSleep:
            String(localized: "menu.stop_reason.mac_sleep")
        case .powerLost:
            String(localized: "menu.stop_reason.power_lost")
        case .lockFailed:
            String(localized: "menu.stop_reason.lock_failed")
        case .timer, .userStop, .maxTime:
            nil
        }
        guard let reasonText else { return nil }
        return String(format: String(localized: "menu.stopped_format"), reasonText)
    }

    func awakeDetailText() -> String? {
        switch snapshot.lifecycle {
        case .idle, .starting:
            return nil
        case .grace:
            guard let end = snapshot.graceEndsAtContinuousMs else { return nil }
            guard let duration = abbreviatedDuration(seconds: remainingSeconds(until: end)) else { return nil }
            return String(format: String(localized: "menu.grace_format"), duration)
        case .active, .warning:
            if let stopping = snapshot.stopping {
                return warningText(for: stopping)
            }
            if snapshot.sessions.contains(where: { $0.endsAtContinuousMs == nil }) {
                if let capEndsAtUnixMs = snapshot.capEndsAtUnixMs {
                    return String(format: String(localized: "menu.stops_by_format"), clockTime(unixMs: capEndsAtUnixMs))
                }
                return String(localized: "menu.until_you_stop")
            }
            guard let end = latestEffectiveContinuousEnd() else { return nil }
            guard let duration = abbreviatedDuration(seconds: remainingSeconds(until: end)) else { return nil }
            return String(format: String(localized: "menu.time_left_format"), duration)
        }
    }

    private func startSession(durationSeconds: UInt64?) {
        execute(engine.startUserSession(durationSeconds: durationSeconds, at: currentEngineTime()))
    }

    var endActionPreference: PhinEndActionPreference {
        switch snapshot.endAction {
        case .sleepAsUsual:
            .sleepAsUsual
        case .lockScreen:
            .lockScreen
        case .sleepNow:
            .sleepNow
        }
    }

    var generalCapChoice: PhinGeneralCapChoice {
        PhinGeneralCapChoice.allCases.first { $0.seconds == snapshot.generalCapSeconds } ?? .twelveHours
    }

    var keepScreenOn: Bool {
        snapshot.keepScreenOn
    }

    var lidOpenBatteryFloorPercent: Int {
        Int(snapshot.lidOpenBatteryFloorPercent)
    }

    var lidOpenHeatLimit: PhinHeatLimitChoice {
        switch snapshot.lidOpenHeatLimit {
        case .nominal, .fair:
            .warm
        case .serious:
            .hot
        case .critical:
            .veryHot
        }
    }

    var batteryTemperatureLimitCelsius: Int {
        Int(snapshot.batteryTemperatureLimitHundredthsCelsius / 100)
    }

    var keepAwakeWithLidClosed: Bool {
        snapshot.keepAwakeWithLidClosed
    }

    var turnOffScreenAndLock: Bool {
        snapshot.turnOffScreenAndLock
    }

    var lidClosedOnlyWhenPluggedIn: Bool {
        snapshot.lidClosedOnlyWhenPluggedIn
    }

    var lidClosedBatteryFloorPercent: Int {
        Int(snapshot.lidClosedBatteryFloorPercent)
    }

    var lidClosedHeatLimit: PhinHeatLimitChoice {
        switch snapshot.lidClosedHeatLimit {
        case .nominal, .fair:
            .warm
        case .serious:
            .hot
        case .critical:
            .veryHot
        }
    }

    var lidClosedBatteryCapChoice: PhinLidClosedBatteryCapChoice {
        PhinLidClosedBatteryCapChoice.allCases.first { $0.seconds == snapshot.lidClosedOnBatteryCapSeconds } ?? .fourHours
    }

    var useLowPowerModeOnBattery: Bool {
        snapshot.useLowPowerModeOnBattery
    }

    var letAgentsUseLidClosed: Bool {
        snapshot.letAgentsUseLidClosed
    }

    var lidGuidanceTitle: String {
        switch snapshot.lidGuidance {
        case .youCanCloseLid:
            String(localized: "menu.you_can_close_lid")
        case .keepOpen:
            String(localized: "menu.keep_lid_open")
        }
    }

    var lidGuidanceDetail: String? {
        if snapshot.lidGuidance == .youCanCloseLid {
            return String(localized: "menu.lid_override_confirmed")
        }
        guard let blocker = snapshot.lidBlocker else { return nil }
        switch blocker.reason {
        case .notAppleSiliconMacBook:
            return String(localized: "menu.lid_blocker.not_apple_silicon")
        case .unsupportedMacOs:
            return String(
                format: String(localized: "menu.lid_blocker.unsupported_macos"),
                SystemFacts.macOSVersionString()
            )
        case .selfTestNeeded:
            return String(localized: "menu.lid_blocker.self_test_needed")
        case .helperNotApproved:
            return String(localized: "menu.lid_blocker.helper_not_approved")
        case .desktopSessionInactive:
            return String(localized: "menu.lid_blocker.desktop_inactive")
        case .lidReadingUnavailable:
            return String(localized: "menu.lid_blocker.lid_reading")
        case .powerReadingUnavailable:
            return String(localized: "menu.lid_blocker.power_reading")
        case .batteryReadingUnavailable:
            return String(localized: "menu.lid_blocker.battery_reading")
        case .thermalReadingUnavailable:
            return String(localized: "menu.lid_blocker.thermal_reading")
        case .batteryFloor, .heat, .helperUnavailable:
            return blocker.detail
        case .chargerRequired:
            return String(localized: "menu.lid_blocker.charger_required")
        case .externalDisplay:
            return String(localized: "menu.lid_blocker.external_display")
        case .lidClosedDisabled:
            return String(localized: "menu.lid_blocker.disabled")
        case .noActiveSession:
            return String(localized: "menu.lid_blocker.no_active_session")
        case .postUpdateCheck:
            if silentPostUpdateCheckFailureDetail != nil {
                return String(localized: "setup.lid_closed.silent_failed")
            }
            return String(localized: "menu.lid_blocker.post_update_check")
        case .checking:
            return String(localized: "menu.lid_blocker.checking")
        }
    }

    var showsLidSetupAction: Bool {
        guard snapshot.lidGuidance == .keepOpen, let reason = snapshot.lidBlocker?.reason else {
            return false
        }
        return reason == .helperNotApproved || reason == .selfTestNeeded || reason == .postUpdateCheck
    }

    var lidGuidanceIsPositive: Bool {
        snapshot.lidGuidance == .youCanCloseLid
    }

    private func configureEngineSettings() {
        #if DEBUG
        let environment = ProcessInfo.processInfo.environment
        let at = currentEngineTime()
        if let value = environment["PHIN_END_ACTION"],
           let preference = PhinEndActionPreference(rawValue: value) {
            engine.setEndAction(action: preference.bridgeValue)
        }
        var effects: [EngineEffect] = []
        if let value = environment["PHIN_GENERAL_CAP_SECONDS"], let seconds = UInt64(value) {
            effects.append(contentsOf: engine.setGeneralCap(seconds: seconds == 0 ? nil : seconds, at: at))
        }
        if let value = environment["PHIN_KEEP_SCREEN_ON"] {
            effects.append(contentsOf: engine.setKeepScreenOn(enabled: value != "0", at: at))
        }
        if !effects.isEmpty {
            execute(effects)
        }
        #endif
    }

    private func publishPlatformFacts() {
        execute(platformFactEffects(at: currentEngineTime()))
        maybeStartSilentPostUpdateCheck()
    }

    private func platformFactEffects(at: EngineTime) -> [EngineEffect] {
        let powerFacts = SystemFacts.powerFacts()
        var effects = engine.powerFactsChanged(
            source: powerFacts.source.bridgeValue,
            batteryPercent: powerFacts.batteryPercent,
            at: at
        )
        effects.append(contentsOf: engine.thermalStateChanged(
            state: SystemFacts.thermalState(),
            at: at
        ))
        effects.append(contentsOf: engine.lowPowerModeChanged(
            enabled: SystemFacts.lowPowerModeEnabled(),
            at: at
        ))
        let lidClosed = SystemFacts.lidClosed()
        handleSelfTestLidReading(lidClosed)
        effects.append(contentsOf: engine.lidReadingChanged(closed: lidClosed, at: at))
        effects.append(contentsOf: engine.externalDisplayChanged(
            connected: SystemFacts.externalDisplayConnected(),
            at: at
        ))
        effects.append(contentsOf: engine.lidEligibilityFactsChanged(
            facts: currentLidEligibilityFacts(),
            at: at
        ))
        return effects
    }

    private func currentLidEligibilityFacts() -> LidEligibilityFacts {
        let readinessState = lidReadinessStore.load()
        let requirement = evaluateLidReadiness(state: readinessState)
        lidReadinessRequirement = requirement
        let debugOverride = debugSelfTestPassedOverride
        var postUpdateCheckIncomplete = silentPostUpdateCheckInProgress
        if case .silentCheckNeeded = requirement {
            postUpdateCheckIncomplete = true
        }
        let selfTestPassed = debugOverride ||
            readinessState.selfTestRecordsByMajor[String(SystemFacts.macOSMajorVersion())]?.passed == true
        return LidEligibilityFacts(
            appleSiliconMacbook: SystemFacts.isAppleSiliconMacBook(),
            testedMacosMajor: SystemFacts.isTestedMacOSMajorVersion(),
            selfTestPassed: selfTestPassed,
            helperApproved: powerHelperIsReadyForOverride,
            postUpdateCheckComplete: debugOverride || !postUpdateCheckIncomplete,
            activeDesktopSession: SystemFacts.ownsActiveDesktopSession()
        )
    }

    private func evaluateLidReadiness(state: LidReadinessState) -> LidReadinessRequirement {
        LidReadinessPolicy.requirement(
            currentMajor: SystemFacts.macOSMajorVersion(),
            currentBuild: SystemFacts.macOSBuildVersion(),
            state: state
        )
    }

    private var debugSelfTestPassedOverride: Bool {
        #if DEBUG
        ProcessInfo.processInfo.environment["PHIN_DEBUG_SELF_TEST_PASSED"] == "1"
        #else
        false
        #endif
    }

    private func maybeStartSilentPostUpdateCheck() {
        guard !silentPostUpdateCheckInProgress,
              powerHelperIsReadyForOverride,
              !snapshot.lidOverrideActive,
              !lidSelfTestIsActive,
              case let .silentCheckNeeded(build) = lidReadinessRequirement,
              !silentPostUpdateCheckAttemptedBuilds.contains(build)
        else {
            return
        }
        silentPostUpdateCheckInProgress = true
        silentPostUpdateCheckFailureDetail = nil
        silentPostUpdateCheckAttemptedBuilds.insert(build)
        powerOverrideGrantController.acquire { [weak self] result in
            let acquired = result["ok"] as? Bool == true
            let acquireDetail = result["detail"] as? String ?? "the helper couldn't apply the lid override"
            guard acquired else {
                Task { @MainActor [weak self] in
                    self?.finishSilentPostUpdateCheck(build: build, succeeded: false, detail: acquireDetail)
                }
                return
            }
            self?.powerOverrideGrantController.release { [weak self] releaseResult in
                let released = releaseResult["ok"] as? Bool == true
                let detail = releaseResult["detail"] as? String ?? "the helper couldn't release the lid override"
                Task { @MainActor [weak self] in
                    self?.finishSilentPostUpdateCheck(
                        build: build,
                        succeeded: released,
                        detail: detail
                    )
                }
            }
        }
    }

    private func finishSilentPostUpdateCheck(build: String, succeeded: Bool, detail: String) {
        silentPostUpdateCheckInProgress = false
        if succeeded {
            var state = lidReadinessStore.load()
            state.recordSilentCheck(macOSMajor: SystemFacts.macOSMajorVersion(), build: build)
            lidReadinessStore.save(state)
            silentPostUpdateCheckFailureDetail = nil
        } else {
            silentPostUpdateCheckFailureDetail = detail
        }
        publishPlatformFacts()
    }

    func retrySilentPostUpdateCheck() {
        guard !silentPostUpdateCheckInProgress else { return }
        silentPostUpdateCheckAttemptedBuilds.removeAll()
        silentPostUpdateCheckFailureDetail = nil
        publishPlatformFacts()
    }

    private var powerHelperIsReadyForOverride: Bool {
        powerHelperServiceStatus == .enabled &&
            powerHelperVersion == PhinPowerHelperConstants.helperVersion &&
            powerHelperError == nil
    }

    #if DEBUG
    private func debugFactsSignature() -> String {
        let defaults = UserDefaults.standard
        return [
            defaults.bool(forKey: "phin.debugLowBatteryEnabled") ? "1" : "0",
            String(defaults.integer(forKey: "phin.debugBatteryPercent")),
            defaults.bool(forKey: "phin.debugHeatEnabled") ? "1" : "0",
            defaults.string(forKey: "phin.debugThermalState") ?? "",
            defaults.string(forKey: "phin.debugBatteryTemperatureMode") ?? "real",
            String(defaults.double(forKey: "phin.debugBatteryTemperatureCelsius")),
        ].joined(separator: "|")
    }
    #endif

    private func sampleBatteryTemperatureIfNeeded(at: EngineTime, effects: inout [EngineEffect]) {
        guard !snapshot.sessions.isEmpty else {
            lastBatteryTemperatureSampleContinuousMs = nil
            if snapshot.batteryTemperatureHundredthsCelsius != nil {
                effects.append(contentsOf: engine.batteryTemperatureChanged(hundredthsCelsius: nil, at: at))
            }
            return
        }
        let shouldSample = lastBatteryTemperatureSampleContinuousMs.map { last in
            at.continuousMs >= last + 60_000
        } ?? true
        guard shouldSample else { return }
        lastBatteryTemperatureSampleContinuousMs = at.continuousMs
        effects.append(contentsOf: engine.batteryTemperatureChanged(
            hundredthsCelsius: SystemFacts.batteryTemperatureHundredthsCelsius(),
            at: at
        ))
    }

    private func startSocketServer() {
        do {
            try engine.startSocketServer()
        } catch {
            print("phin: couldn't start the status socket: \(error.localizedDescription)")
        }
    }

    private func execute(_ initialEffects: [EngineEffect]) {
        var effects = initialEffects
        var index = 0
        while index < effects.count {
            switch effects[index] {
            case let .createIdleSleepAssertion(effectId, assertionName):
                switch PowerAssertions.createIdleSleepAssertion(named: assertionName) {
                case let .success(assertionID):
                    effects.append(contentsOf: engine.idleAssertionApplied(
                        effectId: effectId,
                        assertionId: assertionID,
                        at: currentEngineTime()
                    ))
                case let .failure(error):
                    effects.append(contentsOf: engine.idleAssertionFailed(
                        effectId: effectId,
                        message: error.message,
                        at: currentEngineTime()
                    ))
                }
            case let .releaseIdleSleepAssertion(_, assertionId):
                PowerAssertions.release(assertionId)
            case let .createDisplaySleepAssertion(effectId, assertionName):
                switch PowerAssertions.createDisplaySleepAssertion(named: assertionName) {
                case let .success(assertionID):
                    effects.append(contentsOf: engine.displayAssertionApplied(
                        effectId: effectId,
                        assertionId: assertionID,
                        at: currentEngineTime()
                    ))
                case let .failure(error):
                    effects.append(contentsOf: engine.displayAssertionFailed(
                        effectId: effectId,
                        message: error.message,
                        at: currentEngineTime()
                    ))
                }
            case let .releaseDisplaySleepAssertion(_, assertionId):
                PowerAssertions.release(assertionId)
            case let .acquireLidOverride(effectId):
                powerOverrideGrantController.acquire { [weak self] result in
                    let succeeded = result["ok"] as? Bool == true
                    let resultDetail = result["detail"] as? String ?? "the helper couldn't apply the lid override"
                    Task { @MainActor [weak self] in
                        guard let self else { return }
                        let at = currentEngineTime()
                        if succeeded {
                            powerHelperError = nil
                            execute(engine.lidOverrideAcquired(effectId: effectId, at: at))
                            publishPlatformFacts()
                        } else {
                            let detail = resultDetail
                            powerHelperError = detail
                            execute(engine.lidOverrideAcquireFailed(effectId: effectId, message: detail, at: at))
                        }
                    }
                }
            case let .releaseLidOverride(effectId):
                powerOverrideGrantController.release { [weak self] result in
                    let succeeded = result["ok"] as? Bool == true
                    let detail = result["detail"] as? String ?? "the helper couldn't release the lid override"
                    let alreadyReleased = detail.localizedCaseInsensitiveContains("no active override grant") ||
                        detail.localizedCaseInsensitiveContains("grant expired") ||
                        detail.localizedCaseInsensitiveContains("connection is closed") ||
                        detail.localizedCaseInsensitiveContains("different connection")
                    Task { @MainActor [weak self] in
                        guard let self else { return }
                        let at = currentEngineTime()
                        if succeeded || alreadyReleased {
                            execute(engine.lidOverrideReleased(effectId: effectId, at: at))
                        } else {
                            powerHelperError = detail
                            execute(engine.lidOverrideReleaseFailed(effectId: effectId, message: detail, at: at))
                        }
                    }
                }
            case let .setBatteryLowPowerMode(effectId, enabled):
                powerOverrideGrantController.setBatteryLowPowerMode(enabled: enabled) { [weak self] result in
                    let succeeded = result["ok"] as? Bool == true
                    let resultDetail = result["detail"] as? String ?? "the helper couldn't change Low Power Mode"
                    Task { @MainActor [weak self] in
                        guard let self else { return }
                        let at = currentEngineTime()
                        if succeeded {
                            execute(engine.batteryLowPowerModeApplied(effectId: effectId, enabled: enabled, at: at))
                        } else {
                            let detail = resultDetail
                            execute(engine.batteryLowPowerModeFailed(effectId: effectId, message: detail, at: at))
                        }
                    }
                }
            case let .notifySafetyStopComing(reason, inSeconds):
                SafetyNotifications.stopComing(reason: reason, inSeconds: inSeconds)
            case let .notifySafetyStopped(reason):
                SafetyNotifications.stopped(reason: reason)
            case .lockScreen:
                if !ScreenActions.lockScreen() {
                    print("phin: couldn't lock the screen")
                }
            case let .lockScreenAndConfirm(effectId):
                guard ScreenActions.lockScreen() else {
                    execute(engine.lockScreenConfirmationFailed(effectId: effectId, at: currentEngineTime()))
                    break
                }
                Task { @MainActor [weak self] in
                    guard let self else { return }
                    for _ in 0..<12 {
                        try? await Task.sleep(nanoseconds: 250_000_000)
                        if ScreenActions.screenIsLocked() {
                            execute(engine.lockScreenConfirmed(effectId: effectId, at: currentEngineTime()))
                            return
                        }
                    }
                    execute(engine.lockScreenConfirmationFailed(effectId: effectId, at: currentEngineTime()))
                }
            case .displayOff:
                if !ScreenActions.displayOff() {
                    print("phin: couldn't turn the display off")
                }
            case .sleepNow:
                let helperCanReceiveSleep = powerHelperServiceStatus == .enabled &&
                    powerHelperVersion == PhinPowerHelperConstants.helperVersion
                if helperCanReceiveSleep {
                    powerOverrideGrantController.sleepNow { result in
                        if result["ok"] as? Bool != true {
                            print("phin: helper sleep request failed: \(result["detail"] as? String ?? "unknown error")")
                            _ = ScreenActions.sleepNow(preferringHelper: false)
                        }
                    }
                } else if !ScreenActions.sleepNow(preferringHelper: false) {
                    print("phin: couldn't request sleep")
                }
            }
            index += 1
        }
        continuousNowMs = currentTime()
        snapshot = engine.snapshot()
    }

    private func startTimer() {
        timer = Timer.scheduledTimer(withTimeInterval: 0.5, repeats: true) { [weak self] _ in
            Task { @MainActor [weak self] in
                self?.tick()
            }
        }
    }

    private func startDebugSessionIfRequested() {
        #if DEBUG
        guard ProcessInfo.processInfo.environment["PHIN_DEBUG_AUTOSTART"] == "1" else {
            return
        }
        Task { @MainActor [weak self] in
            self?.startDefaultSession()
        }
        #endif
    }

    private var debugAdjustedDefaultSeconds: UInt64? {
        #if DEBUG
        if let value = ProcessInfo.processInfo.environment["PHIN_SESSION_DURATION_SECONDS"],
           let seconds = UInt64(value), seconds > 0 {
            return seconds
        }
        #endif
        return 3_600
    }

    private func latestEffectiveContinuousEnd() -> UInt64? {
        guard !snapshot.sessions.isEmpty,
              snapshot.sessions.allSatisfy({ $0.endsAtContinuousMs != nil }),
              let latestSessionEnd = snapshot.sessions.compactMap(\.endsAtContinuousMs).max()
        else {
            return nil
        }
        if let capEnd = snapshot.capEndsAtContinuousMs {
            return min(latestSessionEnd, capEnd)
        }
        return latestSessionEnd
    }

    private func remainingSeconds(until continuousEndMs: UInt64) -> UInt64 {
        guard continuousNowMs < continuousEndMs else { return 0 }
        return (continuousEndMs - continuousNowMs + 999) / 1_000
    }

    private func spokenDuration(seconds: UInt64) -> String? {
        let minutes = max(Int((seconds + 59) / 60), 1)
        let formatter = DateComponentsFormatter()
        formatter.allowedUnits = [.hour, .minute]
        formatter.unitsStyle = .full
        formatter.zeroFormattingBehavior = [.dropLeading, .dropTrailing]
        return formatter.string(from: TimeInterval(minutes * 60))?
            .replacingOccurrences(of: ", ", with: " ")
    }

    private func abbreviatedDuration(seconds: UInt64) -> String? {
        let minutes = max(Int((seconds + 59) / 60), 1)
        let formatter = DateComponentsFormatter()
        formatter.allowedUnits = [.hour, .minute]
        formatter.unitsStyle = .abbreviated
        formatter.zeroFormattingBehavior = .pad
        return formatter.string(from: TimeInterval(minutes * 60))
    }

    private func warningText(for stopping: StoppingSnapshot) -> String {
        let detail = switch stopping.reason {
        case .maxTime:
            String(localized: "menu.warning.max_time.detail")
        case .batteryFloor:
            String(localized: "menu.warning.battery.detail")
        case .heat:
            String(localized: "menu.warning.heat.detail")
        case .batteryTemp:
            String(localized: "menu.warning.battery_temp.detail")
        case .timer, .userStop, .powerLost, .lockFailed, .macSleep:
            String(localized: "menu.warning.generic.detail")
        }
        return String(
            format: String(localized: "menu.warning.format"),
            countdownText(seconds: stopping.inSeconds),
            detail
        )
    }

    private func countdownText(seconds: UInt64) -> String {
        if seconds >= 60 {
            let minutes = (seconds + 59) / 60
            if minutes == 1 {
                return String(localized: "menu.countdown.one_minute")
            }
            return String(format: String(localized: "menu.countdown.minutes"), minutes)
        }
        if seconds == 1 {
            return String(localized: "menu.countdown.one_second")
        }
        return String(format: String(localized: "menu.countdown.seconds"), seconds)
    }

    private func clockTime(unixMs: UInt64) -> String {
        let formatter = DateFormatter()
        formatter.timeStyle = .short
        formatter.dateStyle = .none
        return formatter.string(from: Date(timeIntervalSince1970: TimeInterval(unixMs) / 1_000))
    }

    private func currentEngineTime() -> EngineTime {
        EngineTime(continuousMs: currentTime(), unixMs: currentUnixTime())
    }

    private func currentTime() -> UInt64 {
        ContinuousClock.nowMilliseconds()
    }

    private func currentUnixTime() -> UInt64 {
        UInt64(Date().timeIntervalSince1970 * 1_000)
    }

    private static func pillTimeText(remainingSeconds: UInt64) -> String {
        let minutes = max(Int((remainingSeconds + 59) / 60), 1)
        return String(format: "%02d:%02d", minutes / 60, minutes % 60)
    }
}
