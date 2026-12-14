import Foundation

@MainActor
final class PhinAppModel: ObservableObject {
    @Published private(set) var snapshot: EngineSnapshot
    @Published private(set) var continuousNowMs: UInt64

    private let engine: PhinEngineBridge
    private var timer: Timer?

    init(engine: PhinEngineBridge = PhinEngineBridge()) {
        self.engine = engine
        continuousNowMs = ContinuousClock.nowMilliseconds()
        snapshot = engine.snapshot()
        startSocketServer()
        startTimer()
        startDebugSessionIfRequested()
    }

    func startOneHour() {
        execute(engine.startUserSession(
            durationSeconds: defaultSessionSeconds,
            now: currentTime(),
            unixNowMs: currentUnixTime()
        ))
    }

    func stopAllSessions() {
        execute(engine.stopAllSessions(now: currentTime()))
    }

    func tick() {
        continuousNowMs = currentTime()
        execute(engine.tick(now: continuousNowMs))
    }

    var menuBarCountdownText: String? {
        guard snapshot.lifecycle != .idle, let session = snapshot.userSession else {
            return nil
        }
        return Self.pillTimeText(remainingSeconds: remainingSeconds(for: session))
    }

    var menuBarFillLevel: Int {
        guard snapshot.lifecycle != .idle, let session = snapshot.userSession else {
            return 0
        }
        let end = session.endsAtContinuousMs
        let start = session.startedAtContinuousMs
        guard end > start else {
            return 4
        }
        let elapsed = continuousNowMs > start ? min(continuousNowMs - start, end - start) : 0
        let fraction = Double(elapsed) / Double(end - start)
        return min(Int(fraction * 5), 4)
    }

    var isBrewing: Bool {
        snapshot.lifecycle != .idle
    }

    func remainingText() -> String? {
        guard let session = snapshot.userSession else {
            return nil
        }
        let remaining = remainingSeconds(for: session)
        let minutes = max(Int((remaining + 59) / 60), 1)
        let formatter = DateComponentsFormatter()
        formatter.allowedUnits = [.hour, .minute]
        formatter.unitsStyle = .abbreviated
        formatter.zeroFormattingBehavior = .pad
        guard let duration = formatter.string(from: TimeInterval(minutes * 60)) else {
            return nil
        }
        return String(format: String(localized: "menu.time_left_format"), duration)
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
                        now: currentTime()
                    ))
                case let .failure(error):
                    effects.append(contentsOf: engine.idleAssertionFailed(
                        effectId: effectId,
                        message: error.message,
                        now: currentTime()
                    ))
                }
            case let .releaseIdleSleepAssertion(_, assertionId):
                PowerAssertions.release(assertionId)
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
            self?.startOneHour()
        }
        #endif
    }

    private var defaultSessionSeconds: UInt64 {
        #if DEBUG
        if let value = ProcessInfo.processInfo.environment["PHIN_SESSION_DURATION_SECONDS"],
           let seconds = UInt64(value), seconds > 0 {
            return seconds
        }
        #endif
        return 3_600
    }

    private func remainingSeconds(for session: UserSessionSnapshot) -> UInt64 {
        guard continuousNowMs < session.endsAtContinuousMs else {
            return 0
        }
        return (session.endsAtContinuousMs - continuousNowMs + 999) / 1_000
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
