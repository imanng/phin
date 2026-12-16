import CoreGraphics
import Foundation
import IOKit
import IOKit.ps
import SystemConfiguration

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

struct SystemPowerFacts {
    let source: SystemPowerSource
    let batteryPercent: UInt8?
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

    static func externalDisplayConnected() -> Bool {
        var displayCount: UInt32 = 0
        guard CGGetOnlineDisplayList(0, nil, &displayCount) == .success, displayCount > 0 else {
            return false
        }
        var displays = [CGDirectDisplayID](repeating: 0, count: Int(displayCount))
        guard displays.withUnsafeMutableBufferPointer({ buffer in
            CGGetOnlineDisplayList(displayCount, buffer.baseAddress, &displayCount)
        }) == .success else {
            return false
        }
        return displays.prefix(Int(displayCount)).contains { CGDisplayIsBuiltin($0) == 0 }
    }

    static func isAppleSiliconMacBook() -> Bool {
        #if arch(arm64)
        let service = IOServiceGetMatchingService(kIOMainPortDefault, IOServiceMatching("AppleSmartBattery"))
        guard service != 0 else { return false }
        IOObjectRelease(service)
        return true
        #else
        return false
        #endif
    }

    static func macOSMajorVersion() -> Int {
        ProcessInfo.processInfo.operatingSystemVersion.majorVersion
    }

    static func macOSVersionString() -> String {
        let version = ProcessInfo.processInfo.operatingSystemVersion
        return "\(version.majorVersion).\(version.minorVersion).\(version.patchVersion)"
    }

    static func macOSBuildVersion() -> String {
        sysctlString("kern.osversion") ?? "unknown"
    }

    static func macModelIdentifier() -> String {
        sysctlString("hw.model") ?? "unknown"
    }

    static func chipName() -> String {
        sysctlString("machdep.cpu.brand_string") ?? "unknown"
    }

    static func isTestedMacOSMajorVersion() -> Bool {
        LidReadinessPolicy.testedMacOSMajorVersions.contains(macOSMajorVersion())
    }

    static func ownsActiveDesktopSession() -> Bool {
        var consoleUID: uid_t = 0
        var consoleGID: gid_t = 0
        guard SCDynamicStoreCopyConsoleUser(nil, &consoleUID, &consoleGID) != nil else {
            return false
        }
        return consoleUID == geteuid()
    }

    static func powerFacts() -> SystemPowerFacts {
        let snapshot = IOPSCopyPowerSourcesInfo().takeRetainedValue()
        let source: SystemPowerSource
        if let type = IOPSGetProvidingPowerSourceType(snapshot)?.takeUnretainedValue() as String? {
            switch type {
            case "AC Power":
                source = .powerAdapter
            case "Battery Power", "UPS Power":
                source = .battery
            default:
                source = .unknown
            }
        } else {
            source = .unknown
        }

        #if DEBUG
        if let percent = debugBatteryPercentOverride() {
            return SystemPowerFacts(source: source, batteryPercent: percent)
        }
        #endif

        return SystemPowerFacts(source: source, batteryPercent: internalBatteryPercent(snapshot: snapshot))
    }

    static func thermalState() -> ThermalState {
        #if DEBUG
        if let state = debugThermalStateOverride() {
            return state
        }
        #endif

        switch ProcessInfo.processInfo.thermalState {
        case .nominal:
            return .nominal
        case .fair:
            return .fair
        case .serious:
            return .serious
        case .critical:
            return .critical
        @unknown default:
            return .nominal
        }
    }

    static func lowPowerModeEnabled() -> Bool {
        ProcessInfo.processInfo.isLowPowerModeEnabled
    }

    static func batteryTemperatureHundredthsCelsius() -> Int32? {
        #if DEBUG
        switch debugBatteryTemperatureOverride() {
        case .missing:
            return nil
        case let .value(value):
            return value
        case .none:
            break
        }
        #endif

        return readBatteryTemperatureHundredthsCelsius()
    }

    private static func sysctlString(_ name: String) -> String? {
        var size = 0
        guard sysctlbyname(name, nil, &size, nil, 0) == 0, size > 0 else {
            return nil
        }
        var bytes = [CChar](repeating: 0, count: size)
        guard sysctlbyname(name, &bytes, &size, nil, 0) == 0 else {
            return nil
        }
        let end = bytes.firstIndex(of: 0) ?? bytes.count
        return String(decoding: bytes[..<end].map { UInt8(bitPattern: $0) }, as: UTF8.self)
    }

    private static func internalBatteryPercent(snapshot: CFTypeRef) -> UInt8? {
        guard let sources = IOPSCopyPowerSourcesList(snapshot)?.takeRetainedValue() as? [CFTypeRef] else {
            return nil
        }
        for powerSource in sources {
            guard let description = IOPSGetPowerSourceDescription(snapshot, powerSource)?.takeUnretainedValue() as? [String: Any],
                  description[kIOPSTypeKey] as? String == kIOPSInternalBatteryType,
                  let current = numberValue(description[kIOPSCurrentCapacityKey]),
                  let maximum = numberValue(description[kIOPSMaxCapacityKey]),
                  maximum > 0
            else {
                continue
            }
            let percent = (100 * current / maximum).rounded()
            return UInt8(min(max(Int(percent), 0), 100))
        }
        return nil
    }

    private static func readBatteryTemperatureHundredthsCelsius() -> Int32? {
        if let packTemperature = temperatureFromBatteryPack() {
            return packTemperature
        }

        let service = IOServiceGetMatchingService(kIOMainPortDefault, IOServiceMatching("AppleSmartBattery"))
        guard service != 0 else { return nil }
        defer { IOObjectRelease(service) }

        if let raw = registryInteger(service: service, key: "Temperature"),
           let temperature = normalizedTemperatureHundredths(raw: raw) {
            return temperature
        }
        if let data = registryDictionary(service: service, key: "BatteryData"),
           let raw = int32Value(data["Temperature"]),
           let temperature = normalizedTemperatureHundredths(raw: raw) {
            return temperature
        }
        return nil
    }

    private static func temperatureFromBatteryPack() -> Int32? {
        let service = IOServiceGetMatchingService(kIOMainPortDefault, IOServiceMatching("AppleSmartBatteryPack"))
        guard service != 0 else { return nil }
        defer { IOObjectRelease(service) }

        guard let data = registryDictionary(service: service, key: "BatteryData") else {
            return nil
        }
        for key in ["Temperature", "VirtualTemperature"] {
            if let raw = int32Value(data[key]),
               let temperature = normalizedTemperatureHundredths(raw: raw) {
                return temperature
            }
        }
        return nil
    }

    private static func registryInteger(service: io_service_t, key: String) -> Int32? {
        guard let property = IORegistryEntryCreateCFProperty(service, key as CFString, kCFAllocatorDefault, 0) else {
            return nil
        }
        return int32Value(property.takeRetainedValue())
    }

    private static func registryDictionary(service: io_service_t, key: String) -> [String: Any]? {
        guard let property = IORegistryEntryCreateCFProperty(service, key as CFString, kCFAllocatorDefault, 0) else {
            return nil
        }
        return property.takeRetainedValue() as? [String: Any]
    }

    private static func numberValue(_ value: Any?) -> Double? {
        if let number = value as? NSNumber {
            return number.doubleValue
        }
        if let number = value as? Double {
            return number
        }
        if let number = value as? Int {
            return Double(number)
        }
        return nil
    }

    private static func int32Value(_ value: Any?) -> Int32? {
        if let number = value as? NSNumber {
            return number.int32Value
        }
        if let number = value as? Int32 {
            return number
        }
        if let number = value as? Int {
            return Int32(clamping: number)
        }
        return nil
    }

    private static func normalizedTemperatureHundredths(raw: Int32) -> Int32? {
        let celsius = Double(raw) / 100
        guard (-20...80).contains(celsius) else { return nil }
        return raw
    }

    #if DEBUG
    private static func debugBatteryPercentOverride() -> UInt8? {
        if let text = ProcessInfo.processInfo.environment["PHIN_DEBUG_BATTERY_PERCENT"],
           let value = Int(text) {
            return UInt8(min(max(value, 0), 100))
        }
        let key = "phin.debugBatteryPercent"
        guard UserDefaults.standard.bool(forKey: "phin.debugLowBatteryEnabled") else { return nil }
        let value = UserDefaults.standard.object(forKey: key) != nil
            ? UserDefaults.standard.integer(forKey: key)
            : 15
        return UInt8(min(max(value, 0), 100))
    }

    private static func debugThermalStateOverride() -> ThermalState? {
        let defaultsText = UserDefaults.standard.bool(forKey: "phin.debugHeatEnabled")
            ? (UserDefaults.standard.string(forKey: "phin.debugThermalState") ?? "serious")
            : nil
        let text = ProcessInfo.processInfo.environment["PHIN_DEBUG_THERMAL_STATE"] ?? defaultsText
        switch text?.lowercased() {
        case "nominal", "cool":
            return .nominal
        case "fair", "warm":
            return .fair
        case "serious", "hot":
            return .serious
        case "critical", "veryhot", "very_hot", "very hot":
            return .critical
        default:
            return nil
        }
    }

    private enum DebugBatteryTemperatureOverride {
        case none
        case missing
        case value(Int32)
    }

    private static func debugBatteryTemperatureOverride() -> DebugBatteryTemperatureOverride {
        if let text = ProcessInfo.processInfo.environment["PHIN_DEBUG_BATTERY_TEMPERATURE"],
           !text.isEmpty {
            if text == "missing" || text == "none" || text == "null" {
                return .missing
            }
            if let celsius = Double(text) {
                return .value(Int32((celsius * 100).rounded()))
            }
        }

        switch UserDefaults.standard.string(forKey: "phin.debugBatteryTemperatureMode") ?? "real" {
        case "missing":
            return .missing
        case "override":
            let celsius = UserDefaults.standard.object(forKey: "phin.debugBatteryTemperatureCelsius") != nil
                ? UserDefaults.standard.double(forKey: "phin.debugBatteryTemperatureCelsius")
                : 46
            return .value(Int32((celsius * 100).rounded()))
        default:
            return .none
        }
    }
    #endif
}
