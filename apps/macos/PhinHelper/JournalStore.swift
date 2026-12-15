import Foundation

struct LidOverrideJournal: Codable, Equatable {
    var version: Int
    var state: String
    var originalDisableSleep: Int
    var originalBatteryLowPowerMode: Int?
    var originalACLowPowerMode: Int?
    var lowPowerModeSetByPhin: Bool
    var phinBatteryLowPowerMode: Int?
    var phinACLowPowerMode: Int?
    var createdAt: Date
    var updatedAt: Date
    var lastError: String?

    static func applying(original: PowerSettingsSnapshot) -> LidOverrideJournal {
        let now = Date()
        return LidOverrideJournal(
            version: 1,
            state: "applying",
            originalDisableSleep: original.disableSleep,
            originalBatteryLowPowerMode: original.batteryLowPowerMode,
            originalACLowPowerMode: original.acLowPowerMode,
            lowPowerModeSetByPhin: false,
            phinBatteryLowPowerMode: nil,
            phinACLowPowerMode: nil,
            createdAt: now,
            updatedAt: now,
            lastError: nil
        )
    }
}

enum JournalStoreError: Error, LocalizedError {
    case invalidJournal(String)
    case renameFailed(Int32)
    case posixError(String, Int32)

    var errorDescription: String? {
        switch self {
        case let .invalidJournal(detail): return "invalid journal: \(detail)"
        case let .renameFailed(errnoValue): return "journal rename failed with errno \(errnoValue)"
        case let .posixError(operation, errnoValue): return "\(operation) failed with errno \(errnoValue)"
        }
    }
}

final class JournalStore {
    let directoryURL: URL
    let journalURL: URL

    init(directoryPath: String) {
        self.directoryURL = URL(fileURLWithPath: directoryPath, isDirectory: true)
        self.journalURL = self.directoryURL.appendingPathComponent(PhinPowerHelperConstants.journalFilename)
    }

    func load() throws -> LidOverrideJournal? {
        guard FileManager.default.fileExists(atPath: journalURL.path) else { return nil }
        let data: Data
        do {
            data = try Data(contentsOf: journalURL)
        } catch {
            throw JournalStoreError.invalidJournal("unreadable: \(error.localizedDescription)")
        }
        let decoder = JSONDecoder()
        do {
            let journal = try decoder.decode(LidOverrideJournal.self, from: data)
            guard journal.version == 1 else {
                throw JournalStoreError.invalidJournal("unsupported version \(journal.version)")
            }
            return journal
        } catch let error as JournalStoreError {
            throw error
        } catch {
            throw JournalStoreError.invalidJournal("undecodable: \(error.localizedDescription)")
        }
    }

    func write(_ journal: LidOverrideJournal) throws {
        try ensureDirectory()
        let encoder = JSONEncoder()
        encoder.outputFormatting = [.prettyPrinted, .sortedKeys]
        let data = try encoder.encode(journal)

        let temporaryURL = directoryURL.appendingPathComponent(".\(PhinPowerHelperConstants.journalFilename).tmp.\(getpid()).\(UUID().uuidString)")
        guard FileManager.default.createFile(atPath: temporaryURL.path, contents: data, attributes: [
            .posixPermissions: NSNumber(value: 0o600)
        ]) else {
            throw JournalStoreError.invalidJournal("could not create temporary journal")
        }

        do {
            let handle = try FileHandle(forWritingTo: temporaryURL)
            try handle.synchronize()
            try handle.close()
        } catch {
            try? FileManager.default.removeItem(at: temporaryURL)
            throw error
        }

        let result = temporaryURL.path.withCString { source in
            journalURL.path.withCString { destination in
                rename(source, destination)
            }
        }
        if result != 0 {
            let errnoValue = errno
            try? FileManager.default.removeItem(at: temporaryURL)
            throw JournalStoreError.renameFailed(errnoValue)
        }
        try fsyncDirectory()
    }

    func clear() throws {
        if FileManager.default.fileExists(atPath: journalURL.path) {
            try FileManager.default.removeItem(at: journalURL)
        }
        try fsyncDirectory()
    }

    func staleTemporaryFiles() throws -> [String] {
        guard FileManager.default.fileExists(atPath: directoryURL.path) else { return [] }
        return try FileManager.default.contentsOfDirectory(atPath: directoryURL.path)
            .filter { $0.hasPrefix(".\(PhinPowerHelperConstants.journalFilename).tmp.") }
            .sorted()
    }

    private func ensureDirectory() throws {
        if !FileManager.default.fileExists(atPath: directoryURL.path) {
            try FileManager.default.createDirectory(at: directoryURL, withIntermediateDirectories: true, attributes: [
                .posixPermissions: NSNumber(value: 0o700)
            ])
        }
        try FileManager.default.setAttributes([
            .posixPermissions: NSNumber(value: 0o700)
        ], ofItemAtPath: directoryURL.path)
    }

    private func fsyncDirectory() throws {
        let descriptor = directoryURL.path.withCString { open($0, O_RDONLY) }
        guard descriptor >= 0 else {
            throw JournalStoreError.posixError("open journal directory", errno)
        }
        if fsync(descriptor) != 0 {
            let errnoValue = errno
            close(descriptor)
            throw JournalStoreError.posixError("fsync journal directory", errnoValue)
        }
        close(descriptor)
    }
}
