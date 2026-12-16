import CoreGraphics
import Foundation
import MachO

enum ScreenActions {
    private static let loginFrameworkPath = "/System/Library/PrivateFrameworks/login.framework/Versions/Current/login"

    @discardableResult
    static func lockScreen() -> Bool {
        guard let handle = dlopen(loginFrameworkPath, RTLD_NOW) else { return false }
        defer { dlclose(handle) }
        guard let symbol = dlsym(handle, "SACLockScreenImmediate") else { return false }
        typealias LockFunction = @convention(c) () -> Void
        let lock = unsafeBitCast(symbol, to: LockFunction.self)
        lock()
        return true
    }

    static func screenIsLocked() -> Bool {
        guard let dictionary = CGSessionCopyCurrentDictionary() as? [String: Any] else {
            return false
        }
        if let locked = dictionary["CGSSessionScreenIsLocked"] as? Bool {
            return locked
        }
        if let locked = dictionary["CGSSessionScreenIsLocked"] as? NSNumber {
            return locked.boolValue
        }
        return false
    }

    @discardableResult
    static func displayOff() -> Bool {
        let process = Process()
        process.executableURL = URL(fileURLWithPath: "/usr/bin/pmset")
        process.arguments = ["displaysleepnow"]
        do {
            try process.run()
            return true
        } catch {
            print("phin: couldn't turn the display off: \(error.localizedDescription)")
            return false
        }
    }

    @discardableResult
    static func sleepNow(preferringHelper: Bool) -> Bool {
        guard preferringHelper else { return sleepNow() }
        DispatchQueue.global(qos: .userInitiated).async {
            if !sleepNowThroughHelper(), !sleepNow() {
                print("phin: couldn't request sleep through the helper or directly")
            }
        }
        return true
    }

    private static func sleepNowThroughHelper() -> Bool {
        let client = PowerHelperClient()
        defer { client.invalidate() }
        let result = client.call(operation: "sleep_now", timeout: 5) { proxy, done in
            proxy.sleepNow(reply: done)
        }
        if result["ok"] as? Bool == true {
            return true
        }
        print("phin: helper sleep request failed: \(result["detail"] as? String ?? "unknown error")")
        return false
    }

    @discardableResult
    static func sleepNow() -> Bool {
        let process = Process()
        process.executableURL = URL(fileURLWithPath: "/usr/bin/pmset")
        process.arguments = ["sleepnow"]
        do {
            try process.run()
            return true
        } catch {
            print("phin: couldn't request sleep: \(error.localizedDescription)")
            return false
        }
    }
}
