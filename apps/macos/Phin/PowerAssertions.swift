import Foundation
import IOKit.pwr_mgt

struct PowerAssertionFailure: Error {
    let message: String
}

enum PowerAssertions {
    static func createIdleSleepAssertion(named name: String) -> Result<UInt32, PowerAssertionFailure> {
        #if DEBUG
        if ProcessInfo.processInfo.environment["PHIN_FAIL_POWER_ASSERTION"] == "1" {
            return .failure(PowerAssertionFailure(message: "Injected power assertion failure"))
        }
        #endif

        var assertionID = IOPMAssertionID(0)
        let result = IOPMAssertionCreateWithName(
            kIOPMAssertionTypePreventUserIdleSystemSleep as CFString,
            IOPMAssertionLevel(kIOPMAssertionLevelOn),
            name as CFString,
            &assertionID
        )
        guard result == kIOReturnSuccess else {
            return .failure(PowerAssertionFailure(message: "IOPMAssertionCreateWithName failed with IOReturn \(result)"))
        }
        return .success(UInt32(assertionID))
    }

    static func createDisplaySleepAssertion(named name: String) -> Result<UInt32, PowerAssertionFailure> {
        #if DEBUG
        if ProcessInfo.processInfo.environment["PHIN_FAIL_DISPLAY_ASSERTION"] == "1" {
            return .failure(PowerAssertionFailure(message: "Injected display assertion failure"))
        }
        #endif

        var assertionID = IOPMAssertionID(0)
        let result = IOPMAssertionCreateWithName(
            kIOPMAssertionTypePreventUserIdleDisplaySleep as CFString,
            IOPMAssertionLevel(kIOPMAssertionLevelOn),
            name as CFString,
            &assertionID
        )
        guard result == kIOReturnSuccess else {
            return .failure(PowerAssertionFailure(message: "IOPMAssertionCreateWithName failed with IOReturn \(result)"))
        }
        return .success(UInt32(assertionID))
    }

    static func release(_ assertionID: UInt32) {
        IOPMAssertionRelease(IOPMAssertionID(assertionID))
    }
}
