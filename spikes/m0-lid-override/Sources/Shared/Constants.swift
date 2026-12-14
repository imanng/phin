import Foundation

enum PhinM0Constants {
    static let appBundleID = "com.github.imanng.phin.m0spike"
    static let helperBundleID = "com.github.imanng.phin.m0spike.helper"
    static let machServiceName = helperBundleID
    static let daemonPlistName = "\(helperBundleID).plist"
    static let journalDirectoryPath = "/private/var/db/phin-m0"
    static let journalFilename = "lid-override-journal.json"
    static let grantLifetime: TimeInterval = 8
    static let pmsetPath = "/usr/bin/pmset"
}
