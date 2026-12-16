import Foundation

func expect(_ condition: @autoclosure () -> Bool, _ message: String) {
    if !condition() {
        fputs("FAIL: \(message)\n", stderr)
        exit(1)
    }
}

func expectEqual<T: Equatable>(_ actual: @autoclosure () -> T, _ expected: @autoclosure () -> T, _ message: String) {
    let actualValue = actual()
    let expectedValue = expected()
    if actualValue != expectedValue {
        fputs("FAIL: \(message)\nexpected: \(expectedValue)\nactual:   \(actualValue)\n", stderr)
        exit(1)
    }
}

var machine = LidSelfTestMachine()
expectEqual(machine.handle(.start), [.acquireOverride], "starting the self-test acquires the override")
_ = machine.handle(.overrideAcquired)
expectEqual(machine.handle(.lidClosed), [.lockScreen], "closing the lid always locks the screen")
expectEqual(
    machine.handle(.lidOpened(LidSelfTestReopenFacts(
        screenLocked: true,
        closedContinuousSeconds: 31,
        closedAbsoluteSeconds: 31,
        systemSleepDetected: false
    ))),
    [.releaseOverride],
    "a valid reopen releases the override for readback restoration"
)
_ = machine.handle(.overrideReleased)
expectEqual(machine.stage, .passed, "a valid close/reopen cycle passes")


var sleepMachine = LidSelfTestMachine()
_ = sleepMachine.handle(.start)
_ = sleepMachine.handle(.overrideAcquired)
_ = sleepMachine.handle(.lidClosed)
_ = sleepMachine.handle(.lidOpened(LidSelfTestReopenFacts(
    screenLocked: true,
    closedContinuousSeconds: 34,
    closedAbsoluteSeconds: 30,
    systemSleepDetected: false
)))
_ = sleepMachine.handle(.overrideReleased)
expectEqual(sleepMachine.stage, .failed(.macSlept), "continuous and absolute clock divergence fails the self-test as sleep")


var earlyMachine = LidSelfTestMachine()
_ = earlyMachine.handle(.start)
_ = earlyMachine.handle(.overrideAcquired)
_ = earlyMachine.handle(.lidClosed)
_ = earlyMachine.handle(.lidOpened(LidSelfTestReopenFacts(
    screenLocked: true,
    closedContinuousSeconds: 20,
    closedAbsoluteSeconds: 20,
    systemSleepDetected: false
)))
_ = earlyMachine.handle(.overrideReleased)
expectEqual(earlyMachine.stage, .failed(.reopenedTooSoon), "reopening well before about 30 seconds fails the procedure")


var unlockedMachine = LidSelfTestMachine()
_ = unlockedMachine.handle(.start)
_ = unlockedMachine.handle(.overrideAcquired)
_ = unlockedMachine.handle(.lidClosed)
_ = unlockedMachine.handle(.lidOpened(LidSelfTestReopenFacts(
    screenLocked: false,
    closedContinuousSeconds: 31,
    closedAbsoluteSeconds: 31,
    systemSleepDetected: false
)))
_ = unlockedMachine.handle(.overrideReleased)
expectEqual(unlockedMachine.stage, .failed(.screenUnlocked), "an unlocked screen at reopen fails even when the machine stayed awake")


var lockFailureMachine = LidSelfTestMachine()
_ = lockFailureMachine.handle(.start)
_ = lockFailureMachine.handle(.overrideAcquired)
_ = lockFailureMachine.handle(.lidClosed)
_ = lockFailureMachine.handle(.lockFailed)
_ = lockFailureMachine.handle(.lidOpened(LidSelfTestReopenFacts(
    screenLocked: true,
    closedContinuousSeconds: 31,
    closedAbsoluteSeconds: 31,
    systemSleepDetected: false
)))
_ = lockFailureMachine.handle(.overrideReleased)
expectEqual(lockFailureMachine.stage, .failed(.lockUnavailable), "a failed Phin lock attempt cannot prove the required self-lock")


var sleepEventMachine = LidSelfTestMachine()
_ = sleepEventMachine.handle(.start)
_ = sleepEventMachine.handle(.overrideAcquired)
_ = sleepEventMachine.handle(.lidClosed)
_ = sleepEventMachine.handle(.systemSleepDetected)
_ = sleepEventMachine.handle(.lidOpened(LidSelfTestReopenFacts(
    screenLocked: true,
    closedContinuousSeconds: 31,
    closedAbsoluteSeconds: 31,
    systemSleepDetected: false
)))
_ = sleepEventMachine.handle(.overrideReleased)
expectEqual(sleepEventMachine.stage, .failed(.macSlept), "a sleep notification during the closed period fails the self-test")


var restoreFailureMachine = LidSelfTestMachine()
_ = restoreFailureMachine.handle(.start)
_ = restoreFailureMachine.handle(.overrideAcquired)
_ = restoreFailureMachine.handle(.lidClosed)
_ = restoreFailureMachine.handle(.lidOpened(LidSelfTestReopenFacts(
    screenLocked: true,
    closedContinuousSeconds: 31,
    closedAbsoluteSeconds: 31,
    systemSleepDetected: false
)))
_ = restoreFailureMachine.handle(.overrideReleaseFailed("readback still shows disablesleep on"))
expectEqual(
    restoreFailureMachine.stage,
    .failed(.restorationFailed("readback still shows disablesleep on")),
    "release readback failure is a self-test failure even after a valid closed period"
)


var acquireFailureMachine = LidSelfTestMachine()
_ = acquireFailureMachine.handle(.start)
_ = acquireFailureMachine.handle(.overrideFailed("helper rejected the caller"))
expectEqual(
    acquireFailureMachine.stage,
    .failed(.acquireFailed("helper rejected the caller")),
    "an override acquisition failure explains what failed without waiting for lid input"
)


var cancelMachine = LidSelfTestMachine()
_ = cancelMachine.handle(.start)
_ = cancelMachine.handle(.overrideAcquired)
expectEqual(cancelMachine.handle(.cancel), [.releaseOverride], "cancelling after acquisition releases the override")
expectEqual(cancelMachine.stage, .idle, "cancelling returns the self-test to idle")


var completedMachine = LidSelfTestMachine()
_ = completedMachine.handle(.start)
_ = completedMachine.handle(.overrideAcquired)
_ = completedMachine.handle(.lidClosed)
_ = completedMachine.handle(.lidOpened(LidSelfTestReopenFacts(
    screenLocked: true,
    closedContinuousSeconds: 30,
    closedAbsoluteSeconds: 30,
    systemSleepDetected: false
)))
_ = completedMachine.handle(.overrideReleased)
expectEqual(completedMachine.stage, .passed, "the reset fixture reaches a passing result")
expectEqual(completedMachine.handle(.cancel), [], "dismissing a completed self-test does not release again")
expectEqual(completedMachine.stage, .idle, "dismissing a completed self-test resets the machine so current readiness can be shown")


var readinessState = LidReadinessState()
expectEqual(
    LidReadinessPolicy.requirement(currentMajor: 27, currentBuild: "26B131", state: readinessState),
    .selfTestNeeded,
    "a tested macOS major without a passing self-test needs the self-test"
)
readinessState.recordSelfTest(
    macOSMajor: 27,
    macOSBuild: "26B131",
    macOSVersion: "27.2.1",
    modelIdentifier: "Mac14,9",
    chipName: "Apple M2 Pro",
    passed: true,
    failureDetail: nil,
    testedAtUnixSeconds: 1_796_516_640
)
expectEqual(
    LidReadinessPolicy.requirement(currentMajor: 27, currentBuild: "26B131", state: readinessState),
    .ready,
    "a passing self-test on the same build is ready"
)
expectEqual(
    LidReadinessPolicy.requirement(currentMajor: 27, currentBuild: "26C20", state: readinessState),
    .silentCheckNeeded(build: "26C20"),
    "a new build for the same tested macOS major needs the silent post-update check"
)
readinessState.recordSilentCheck(macOSMajor: 27, build: "26C20")
expectEqual(
    LidReadinessPolicy.requirement(currentMajor: 27, currentBuild: "26C20", state: readinessState),
    .ready,
    "a successful silent check marks the new minor build ready"
)


expectEqual(
    LidReadinessPolicy.requirement(currentMajor: 26, currentBuild: "24A1", state: readinessState),
    .untestedMajor(macOSMajor: 26),
    "an untested macOS major remains unavailable"
)
expectEqual(
    LidReadinessPolicy.requirement(
        currentMajor: 28,
        currentBuild: "28A1",
        state: readinessState,
        testedMajors: [27, 28]
    ),
    .selfTestNeeded,
    "a newly tested macOS major still needs a fresh self-test even when another major passed"
)


let defaultsSuiteName = "phin.lidreadiness.tests.\(UUID().uuidString)"
let testDefaults = UserDefaults(suiteName: defaultsSuiteName)!
defer { testDefaults.removePersistentDomain(forName: defaultsSuiteName) }
let readinessStore = LidReadinessStore(defaults: testDefaults)
readinessStore.save(readinessState)
expectEqual(
    readinessStore.load(),
    readinessState,
    "lid readiness results persist per macOS major in local defaults"
)


let issueRecord = readinessState.selfTestRecordsByMajor["27"]!
let issueURL = LidSelfTestIssueReport.url(for: issueRecord)!
let issueComponents = URLComponents(url: issueURL, resolvingAgainstBaseURL: false)!
expectEqual(issueComponents.host, "github.com", "share result opens the project GitHub repository")
expectEqual(issueComponents.path, "/imanng/phin/issues/new", "share result opens a new issue without submitting it")
let issueItems = Dictionary<String, String>(uniqueKeysWithValues: (issueComponents.queryItems ?? []).map { ($0.name, $0.value ?? "") })
expect(issueItems["title"]?.contains("passed") == true, "the issue title contains the self-test result")
expect(issueItems["body"]?.contains("Mac14,9") == true, "the issue body contains the Mac model")
expect(issueItems["body"]?.contains("Apple M2 Pro") == true, "the issue body contains the chip")
expect(issueItems["body"]?.contains("26B131") == true, "the issue body contains the macOS build")
expect(issueItems["body"]?.contains("passed") == true, "the issue body contains the result")

var failingIssueRecord = issueRecord
failingIssueRecord.passed = false
failingIssueRecord.failureDetail = "the lid was reopened before about 30 seconds had passed"
let failingIssueURL = LidSelfTestIssueReport.url(for: failingIssueRecord)!
let failingIssueComponents = URLComponents(url: failingIssueURL, resolvingAgainstBaseURL: false)!
let failingIssueItems = Dictionary<String, String>(uniqueKeysWithValues: (failingIssueComponents.queryItems ?? []).map { ($0.name, $0.value ?? "") })
expect(failingIssueItems["title"]?.contains("failed") == true, "a failure report title contains the failure result")
expect(failingIssueItems["body"]?.contains("reopened before about 30 seconds") == true, "a failure report body contains what failed")


var overrideLostMachine = LidSelfTestMachine()
_ = overrideLostMachine.handle(.start)
_ = overrideLostMachine.handle(.overrideAcquired)
_ = overrideLostMachine.handle(.lidClosed)
expectEqual(
    overrideLostMachine.handle(.overrideLost("grant renewal failed")),
    [.releaseOverride],
    "losing the override during the closed period still releases any remaining grant"
)
_ = overrideLostMachine.handle(.overrideReleased)
expectEqual(
    overrideLostMachine.stage,
    .failed(.overrideLost("grant renewal failed")),
    "losing the override during the test cannot produce a pass"
)


var duplicateStartMachine = LidSelfTestMachine()
_ = duplicateStartMachine.handle(.start)
_ = duplicateStartMachine.handle(.overrideAcquired)
expectEqual(duplicateStartMachine.handle(.start), [], "starting an active self-test again does not acquire a second grant")
expectEqual(duplicateStartMachine.stage, .waitingForLidClose, "the active self-test is undisturbed")


var failedReadinessState = LidReadinessState()
failedReadinessState.recordSelfTest(
    macOSMajor: 27,
    macOSBuild: "26B131",
    macOSVersion: "27.2.1",
    modelIdentifier: "Mac14,9",
    chipName: "Apple M2 Pro",
    passed: false,
    failureDetail: "your Mac went to sleep during the test",
    testedAtUnixSeconds: 1_796_516_640
)
expectEqual(
    LidReadinessPolicy.requirement(currentMajor: 27, currentBuild: "26B131", state: failedReadinessState),
    .selfTestNeeded,
    "a failed self-test does not mark that macOS major ready"
)

print("lid readiness tests passed")
