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
