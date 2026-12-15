import Foundation
import IOKit.ps

final class PlatformFactMonitor: @unchecked Sendable {
    private let onFactsChanged: @MainActor () -> Void
    private var powerRunLoopSource: CFRunLoopSource?
    private var observers: [NSObjectProtocol] = []

    init(onFactsChanged: @escaping @MainActor () -> Void) {
        self.onFactsChanged = onFactsChanged
    }

    func start() {
        startPowerSourceMonitor()
        startNotificationMonitors()
    }

    private func startPowerSourceMonitor() {
        guard powerRunLoopSource == nil else { return }
        let context = Unmanaged.passUnretained(self).toOpaque()
        guard let source = IOPSNotificationCreateRunLoopSource({ context in
            guard let context else { return }
            Unmanaged<PlatformFactMonitor>.fromOpaque(context)
                .takeUnretainedValue()
                .scheduleFactsChanged()
        }, context)?.takeRetainedValue() else {
            return
        }
        powerRunLoopSource = source
        CFRunLoopAddSource(CFRunLoopGetMain(), source, .commonModes)
    }

    private func startNotificationMonitors() {
        guard observers.isEmpty else { return }
        for name in [
            ProcessInfo.thermalStateDidChangeNotification,
            NSNotification.Name.NSProcessInfoPowerStateDidChange,
        ] {
            observers.append(NotificationCenter.default.addObserver(
                forName: name,
                object: nil,
                queue: .main
            ) { [weak self] _ in
                self?.scheduleFactsChanged()
            })
        }
    }

    private func scheduleFactsChanged() {
        MainActor.assumeIsolated {
            onFactsChanged()
        }
    }

    deinit {
        if let powerRunLoopSource {
            CFRunLoopSourceInvalidate(powerRunLoopSource)
        }
        for observer in observers {
            NotificationCenter.default.removeObserver(observer)
        }
    }
}
