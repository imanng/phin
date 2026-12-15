import Foundation

@objc(PhinPowerHelperProtocol)
protocol PhinPowerHelperProtocol {
    func ping(reply: @escaping (NSDictionary) -> Void)
    func acquireOverride(reply: @escaping (NSDictionary) -> Void)
    func renewOverride(grantID: String, reply: @escaping (NSDictionary) -> Void)
    func releaseOverride(grantID: String, reply: @escaping (NSDictionary) -> Void)
    func setBatteryLowPowerMode(enabled: Bool, grantID: String, reply: @escaping (NSDictionary) -> Void)
    func sleepNow(reply: @escaping (NSDictionary) -> Void)
    func helperStatus(reply: @escaping (NSDictionary) -> Void)
    func recoverNow(reply: @escaping (NSDictionary) -> Void)
}
