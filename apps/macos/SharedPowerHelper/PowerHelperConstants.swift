import Foundation

enum PhinPowerHelperConstants {
    static let appBundleID = "dev.anng.phin"
    static let helperBundleID = "dev.anng.phin.helper"
    static let machServiceName = helperBundleID
    static let daemonPlistName = "\(helperBundleID).plist"
    static let journalDirectoryPath = "/private/var/db/phin"
    static let journalFilename = "lid-override-journal.json"
    static let grantLifetime: TimeInterval = 8
    static let helperVersion = 1
    static let pmsetPath = "/usr/bin/pmset"
}
