import Foundation

@objc(PhinM0HelperProtocol)
protocol PhinM0HelperProtocol {
    func ping(reply: @escaping (NSDictionary) -> Void)
    func acquireOverride(reply: @escaping (NSDictionary) -> Void)
    func renewOverride(grantID: String, reply: @escaping (NSDictionary) -> Void)
    func releaseOverride(grantID: String, reply: @escaping (NSDictionary) -> Void)
    func setLowPowerMode(enabled: Bool, grantID: String, reply: @escaping (NSDictionary) -> Void)
    func helperStatus(reply: @escaping (NSDictionary) -> Void)
    func recoverNow(reply: @escaping (NSDictionary) -> Void)
}
