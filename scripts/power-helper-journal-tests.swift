import Foundation

enum JournalTestError: Error, LocalizedError {
    case failed(String)

    var errorDescription: String? {
        switch self {
        case let .failed(detail): return detail
        }
    }
}

func runJournalTests() throws -> NSDictionary {
    let root = URL(fileURLWithPath: NSTemporaryDirectory())
        .appendingPathComponent("phin-power-helper-journal-test-\(UUID().uuidString)", isDirectory: true)
    let store = JournalStore(directoryPath: root.path)
    var checks: [[String: Any]] = []

    func check(_ name: String, _ condition: Bool, _ detail: String) throws {
        checks.append(["name": name, "ok": condition, "detail": detail])
        if !condition { throw JournalTestError.failed("\(name): \(detail)") }
    }

    defer {
        try? FileManager.default.removeItem(at: root)
    }

    let original = PowerSettingsSnapshot(disableSleep: 0, batteryLowPowerMode: 0, acLowPowerMode: 0)
    var journal = LidOverrideJournal.applying(original: original)
    try store.write(journal)
    let loaded = try store.load()
    try check("write-load", loaded == journal, "a written journal decodes to the same value")

    let journalData = try Data(contentsOf: store.journalURL)
    let decoded = try JSONDecoder().decode(LidOverrideJournal.self, from: journalData)
    try check("complete-file", decoded == journal, "the final journal is a complete JSON document")

    let stale = root.appendingPathComponent(".\(PhinPowerHelperConstants.journalFilename).tmp.interrupted")
    try "not json".write(to: stale, atomically: false, encoding: .utf8)
    let staleFiles = try store.staleTemporaryFiles()
    try check("stale-temp-visible", staleFiles.contains(stale.lastPathComponent), "an interrupted temp write is visible for diagnostics")
    let afterInterruptedWrite = try store.load()
    try check("stale-temp-ignored", afterInterruptedWrite == journal, "an interrupted temp write does not affect the complete journal")

    journal.state = "applied"
    journal.updatedAt = Date().addingTimeInterval(1)
    try store.write(journal)
    try check("atomic-replace", try store.load() == journal, "renaming replaces the prior complete journal")

    try store.clear()
    try check("clear", try store.load() == nil, "clearing removes the journal")

    try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true)
    try "half-json".write(to: store.journalURL, atomically: false, encoding: .utf8)
    var corruptRejected = false
    do {
        _ = try store.load()
    } catch {
        corruptRejected = true
    }
    try check("corrupt-rejected", corruptRejected, "a corrupt final file is rejected rather than treated as authoritative")

    let attributes = try FileManager.default.attributesOfItem(atPath: store.journalURL.path)
    let permissions = (attributes[.posixPermissions] as? NSNumber)?.intValue ?? 0
    try check("permissions-recorded", permissions != 0, "test file permissions can be inspected; production root ownership is checked by the hardware wizard")

    return [
        "ok": true,
        "operation": "test_journal",
        "detail": "journal tests passed",
        "checks": checks
    ]
}
