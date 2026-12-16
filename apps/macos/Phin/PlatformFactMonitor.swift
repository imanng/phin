import AppKit
import CoreGraphics
import Foundation
import IOKit
import IOKit.ps

private func phinDisplayReconfigurationCallback(
    _: CGDirectDisplayID,
    _: CGDisplayChangeSummaryFlags,
    context: UnsafeMutableRawPointer?
) {
    guard let context else { return }
    let monitor = Unmanaged<PlatformFactMonitor>.fromOpaque(context).takeUnretainedValue()
    Task { @MainActor in
        monitor.scheduleFactsChanged()
    }
}

private func phinLidInterestCallback(
    refcon: UnsafeMutableRawPointer?,
    _: io_service_t,
    _: UInt32,
    _: UnsafeMutableRawPointer?
) {
    guard let refcon else { return }
    let monitor = Unmanaged<PlatformFactMonitor>.fromOpaque(refcon).takeUnretainedValue()
    Task { @MainActor in
        monitor.scheduleFactsChanged()
    }
}

final class PlatformFactMonitor: @unchecked Sendable {
    private let onFactsChanged: @MainActor () -> Void
    private let onSystemSleep: @MainActor () -> Void
    private var powerRunLoopSource: CFRunLoopSource?
    private var displayCallbackRegistered = false
    private var lidNotificationPort: IONotificationPortRef?
    private var lidNotifier: io_object_t = 0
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
        startDisplayMonitor()
        startLidMonitor()
        startNotificationMonitors()
    }

    private func startLidMonitor() {
        guard lidNotificationPort == nil else { return }
        let service = IOServiceGetMatchingService(kIOMainPortDefault, IOServiceMatching("IOPMrootDomain"))
        guard service != 0 else { return }
        defer { IOObjectRelease(service) }

        guard let port = IONotificationPortCreate(kIOMainPortDefault) else { return }
        let source = IONotificationPortGetRunLoopSource(port).takeUnretainedValue()
        CFRunLoopAddSource(CFRunLoopGetMain(), source, .commonModes)
        let result = IOServiceAddInterestNotification(
            port,
            service,
            kIOGeneralInterest,
            phinLidInterestCallback,
            Unmanaged.passUnretained(self).toOpaque(),
            &lidNotifier
        )
        guard result == KERN_SUCCESS else {
            IONotificationPortDestroy(port)
            return
        }
        lidNotificationPort = port
    }

    private func startDisplayMonitor() {
        guard !displayCallbackRegistered else { return }
        let context = Unmanaged.passUnretained(self).toOpaque()
        displayCallbackRegistered = CGDisplayRegisterReconfigurationCallback(
            phinDisplayReconfigurationCallback,
            context
        ) == .success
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

    fileprivate func scheduleFactsChanged() {
        MainActor.assumeIsolated {
            onFactsChanged()
        }
    }

    deinit {
        if lidNotifier != 0 {
            IOObjectRelease(lidNotifier)
        }
        if let lidNotificationPort {
            IONotificationPortDestroy(lidNotificationPort)
        }
        if displayCallbackRegistered {
            let context = Unmanaged.passUnretained(self).toOpaque()
            CGDisplayRemoveReconfigurationCallback(phinDisplayReconfigurationCallback, context)
        }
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
