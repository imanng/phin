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

    private let engine: PhinEngineBridge
    private var timer: Timer?
    private var factMonitor: PlatformFactMonitor?
    private var lastLidClosed: Bool?
    private var lastBatteryTemperatureSampleContinuousMs: UInt64?
    #if DEBUG
    private var lastDebugFactsSignature: String?
    #endif

    init(engine: PhinEngineBridge = PhinEngineBridge()) {
        self.engine = engine
        continuousNowMs = ContinuousClock.nowMilliseconds()
        snapshot = engine.snapshot()
        configureEngineSettings()
        publishPlatformFacts()
        startSocketServer()
        factMonitor = PlatformFactMonitor { [weak self] in
            self?.publishPlatformFacts()
        }
        factMonitor?.start()
        startTimer()
        startDebugSessionIfRequested()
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

    func setEndActionPreference(_ preference: PhinEndActionPreference) {
        UserDefaults.standard.set(preference.rawValue, forKey: "phin.endAction")
        engine.setEndAction(action: preference.bridgeValue)
        execute([])
    }

    func setGeneralCapPreference(_ preference: PhinGeneralCapChoice) {
        UserDefaults.standard.set(preference.rawValue, forKey: "phin.generalCapChoice")
        if let seconds = preference.seconds {
            UserDefaults.standard.set(Int(seconds), forKey: "phin.generalCapSeconds")
        } else {
            UserDefaults.standard.set(0, forKey: "phin.generalCapSeconds")
        }
        execute(engine.setGeneralCap(seconds: preference.seconds, at: currentEngineTime()))
    }

    func setKeepScreenOnPreference(_ enabled: Bool) {
        UserDefaults.standard.set(enabled, forKey: "phin.keepScreenOn")
        execute(engine.setKeepScreenOn(enabled: enabled, at: currentEngineTime()))
    }

    func setLidOpenBatteryFloorPreference(_ percent: Int) {
        UserDefaults.standard.set(percent, forKey: "phin.lidOpenBatteryFloorPercent")
        execute(engine.setLidOpenBatteryFloorPercent(percent: UInt8(percent), at: currentEngineTime()))
    }

    func setLidOpenHeatLimitPreference(_ preference: PhinHeatLimitChoice) {
        UserDefaults.standard.set(preference.rawValue, forKey: "phin.lidOpenHeatLimit")
        execute(engine.setLidOpenHeatLimit(limit: preference.bridgeValue, at: currentEngineTime()))
    }

    func setBatteryTemperatureLimitPreference(_ celsius: Int) {
        UserDefaults.standard.set(celsius, forKey: "phin.batteryTemperatureLimitCelsius")
        execute(engine.setBatteryTemperatureLimitHundredthsCelsius(
            hundredthsCelsius: Int32(celsius * 100),
            at: currentEngineTime()
        ))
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
        var effects: [EngineEffect] = []

        if let lidClosed = SystemFacts.lidClosed(), lidClosed != lastLidClosed {
            lastLidClosed = lidClosed
            effects.append(contentsOf: engine.lidStateChanged(closed: lidClosed, at: at))
        }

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
            String(format: String(localized: "menu.start_blocked.battery"), configuredLidOpenBatteryFloorPercent)
        case .heat:
            String(localized: "menu.start_blocked.heat")
        case .batteryTemp:
            String(localized: "menu.start_blocked.battery_temp")
        case .timer, .userStop, .maxTime:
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

    private func configureEngineSettings() {
        let at = currentEngineTime()
        engine.setEndAction(action: configuredEndAction)
        execute(engine.setGeneralCap(seconds: configuredGeneralCapSeconds, at: at))
        execute(engine.setKeepScreenOn(enabled: configuredKeepScreenOn, at: at))
        execute(engine.setLidOpenBatteryFloorPercent(
            percent: UInt8(configuredLidOpenBatteryFloorPercent),
            at: at
        ))
        execute(engine.setLidOpenHeatLimit(limit: configuredLidOpenHeatLimit.bridgeValue, at: at))
        execute(engine.setBatteryTemperatureLimitHundredthsCelsius(
            hundredthsCelsius: Int32(configuredBatteryTemperatureLimitCelsius * 100),
            at: at
        ))
    }

    private var configuredEndAction: EndAction {
        var value = UserDefaults.standard.string(forKey: "phin.endAction") ?? "sleepAsUsual"
        #if DEBUG
        value = ProcessInfo.processInfo.environment["PHIN_END_ACTION"] ?? value
        #endif
        return PhinEndActionPreference(rawValue: value)?.bridgeValue ?? .sleepAsUsual
    }

    private var configuredGeneralCapSeconds: UInt64? {
        var text: String?
        #if DEBUG
        text = ProcessInfo.processInfo.environment["PHIN_GENERAL_CAP_SECONDS"]
        #endif
        if text == nil, UserDefaults.standard.object(forKey: "phin.generalCapSeconds") != nil {
            text = String(UserDefaults.standard.integer(forKey: "phin.generalCapSeconds"))
        }
        guard let text, let seconds = UInt64(text) else {
            return 43_200
        }
        return seconds == 0 ? nil : seconds
    }

    private var configuredLidOpenBatteryFloorPercent: Int {
        guard UserDefaults.standard.object(forKey: "phin.lidOpenBatteryFloorPercent") != nil else {
            return 20
        }
        return min(max(UserDefaults.standard.integer(forKey: "phin.lidOpenBatteryFloorPercent"), 10), 50)
    }

    private var configuredLidOpenHeatLimit: PhinHeatLimitChoice {
        PhinHeatLimitChoice(rawValue: UserDefaults.standard.string(forKey: "phin.lidOpenHeatLimit") ?? "") ?? .hot
    }

    private var configuredBatteryTemperatureLimitCelsius: Int {
        guard UserDefaults.standard.object(forKey: "phin.batteryTemperatureLimitCelsius") != nil else {
            return 45
        }
        return min(max(UserDefaults.standard.integer(forKey: "phin.batteryTemperatureLimitCelsius"), 40), 50)
    }

    private var configuredKeepScreenOn: Bool {
        #if DEBUG
        if let value = ProcessInfo.processInfo.environment["PHIN_KEEP_SCREEN_ON"] {
            return value != "0"
        }
        #endif
        guard UserDefaults.standard.object(forKey: "phin.keepScreenOn") != nil else {
            return true
        }
        return UserDefaults.standard.bool(forKey: "phin.keepScreenOn")
    }

    private func publishPlatformFacts() {
        execute(platformFactEffects(at: currentEngineTime()))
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
        return effects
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
            case let .notifySafetyStopComing(reason, inSeconds):
                SafetyNotifications.stopComing(reason: reason, inSeconds: inSeconds)
            case let .notifySafetyStopped(reason):
                SafetyNotifications.stopped(reason: reason)
            case .lockScreen:
                if !ScreenActions.lockScreen() {
                    print("phin: couldn't lock the screen")
                }
            case .sleepNow:
                if !ScreenActions.sleepNow() {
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
        case .timer, .userStop:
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
