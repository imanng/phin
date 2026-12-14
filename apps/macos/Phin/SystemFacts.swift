import Foundation
import IOKit
import IOKit.ps

enum SystemPowerSource {
    case unknown
    case powerAdapter
    case battery

    var bridgeValue: PowerSource {
        switch self {
        case .unknown:
            .unknown
        case .powerAdapter:
            .powerAdapter
        case .battery:
            .battery
        }
    }
}

enum SystemFacts {
    static func lidClosed() -> Bool? {
        let service = IOServiceGetMatchingService(kIOMainPortDefault, IOServiceMatching("IOPMrootDomain"))
        guard service != 0 else { return nil }
        defer { IOObjectRelease(service) }
        guard let property = IORegistryEntryCreateCFProperty(
            service,
            "AppleClamshellState" as CFString,
            kCFAllocatorDefault,
            0
        ) else {
            return nil
        }
        let value = property.takeRetainedValue()
        if let closed = value as? Bool {
            return closed
        }
        if let closed = value as? NSNumber {
            return closed.boolValue
        }
        return nil
    }

    static func powerSource() -> SystemPowerSource {
        let snapshot = IOPSCopyPowerSourcesInfo().takeRetainedValue()
        guard let type = IOPSGetProvidingPowerSourceType(snapshot)?.takeUnretainedValue() as String? else {
            return .unknown
        }
        switch type {
        case "AC Power":
            return .powerAdapter
        case "Battery Power", "UPS Power":
            return .battery
        default:
            return .unknown
        }
    }
}
