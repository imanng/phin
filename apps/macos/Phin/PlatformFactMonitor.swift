import AppKit
import Foundation
import IOKit.ps

final class PlatformFactMonitor: @unchecked Sendable {
    private let onFactsChanged: @MainActor () -> Void
    private let onSystemSleep: @MainActor () -> Void
    private var powerRunLoopSource: CFRunLoopSource?
    private var defaultCenterObservers: [NSObjectProtocol] = []
    private var workspaceObservers: [NSObjectProtocol] = []
    private var systemSleepPending = false

    init(
        onFactsChanged: @escaping @MainActor () -> Void,
        onSystemSleep: @escaping @MainActor () -> Void
    ) {
        self.onFactsChanged = onFactsChanged
        self.onSystemSleep = onSystemSleep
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
        guard defaultCenterObservers.isEmpty, workspaceObservers.isEmpty else { return }
        for name in [
            ProcessInfo.thermalStateDidChangeNotification,
            NSNotification.Name.NSProcessInfoPowerStateDidChange,
        ] {
            defaultCenterObservers.append(NotificationCenter.default.addObserver(
                forName: name,
                object: nil,
                queue: .main
            ) { [weak self] _ in
                self?.scheduleFactsChanged()
            })
        }
        workspaceObservers.append(NSWorkspace.shared.notificationCenter.addObserver(
            forName: NSWorkspace.willSleepNotification,
            object: nil,
            queue: .main
        ) { [weak self] _ in
            self?.noteSystemWillSleep()
        })
        workspaceObservers.append(NSWorkspace.shared.notificationCenter.addObserver(
            forName: NSWorkspace.didWakeNotification,
            object: nil,
            queue: .main
        ) { [weak self] _ in
            self?.noteSystemDidWake()
        })
    }

    private func noteSystemWillSleep() {
        MainActor.assumeIsolated {
            systemSleepPending = true
        }
    }

    private func noteSystemDidWake() {
        MainActor.assumeIsolated {
            guard systemSleepPending else { return }
            systemSleepPending = false
            onSystemSleep()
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
        for observer in defaultCenterObservers {
            NotificationCenter.default.removeObserver(observer)
        }
        for observer in workspaceObservers {
            NSWorkspace.shared.notificationCenter.removeObserver(observer)
        }
    }
}
