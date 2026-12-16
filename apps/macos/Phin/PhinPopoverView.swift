import SwiftUI

struct PhinPopoverView: View {
    @ObservedObject var model: PhinAppModel
    @AppStorage("phin.hasStartedFirstSession") private var hasStartedFirstSession = false

    var body: some View {
        Group {
            if model.showingLidClosedSetup {
                LidClosedSetupView(model: model)
            } else {
                switch model.snapshot.lifecycle {
                case .starting, .active, .warning, .grace:
                    AwakePopoverView(model: model)
                case .idle:
                    if hasStartedFirstSession {
                        MenuOffPopoverView(model: model)
                    } else {
                        WelcomePopoverView(startBlockerText: model.startBlockerText) {
                            hasStartedFirstSession = true
                            model.startDefaultSession()
                        }
                    }
                }
            }
        }
    }
}

struct PhinBrandMark: View {
    var size: CGFloat = 28

    var body: some View {
        Image(nsImage: MenuBarGlyph.image(fillLevel: 0, showsDrop: false))
            .renderingMode(.template)
            .resizable()
            .foregroundStyle(PhinTheme.accentText)
            .frame(width: size, height: size)
            .accessibilityHidden(true)
    }
}

private struct PopoverHeader: View {
    @Environment(\.openSettings) private var openSettings

    var body: some View {
        HStack(spacing: 9) {
            PhinBrandMark(size: 28)
            Text("Phin")
                .font(.system(size: 18, weight: .semibold))
            Spacer()
            Button("menu.settings") {
                openSettings()
            }
            .buttonStyle(.borderless)
            .foregroundStyle(.secondary)
            .frame(minHeight: 44)
            .contentShape(Rectangle())
        }
        .frame(minHeight: 32)
    }
}

private struct MenuOffPopoverView: View {
    @ObservedObject var model: PhinAppModel
    @AppStorage("phin.durationChoice") private var durationChoice = PhinDurationChoice.oneHour.rawValue

    private var selectedDuration: PhinDurationChoice {
        PhinDurationChoice(rawValue: durationChoice) ?? .oneHour
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 14) {
            PopoverHeader()

            if model.snapshot.lastError != nil {
                HStack(alignment: .top, spacing: 10) {
                    Image(systemName: "exclamationmark.triangle.fill")
                        .foregroundStyle(.orange)
                    VStack(alignment: .leading, spacing: 3) {
                        Text("menu.assertion_failed.title")
                            .font(.subheadline.weight(.semibold))
                        Text("menu.assertion_failed.body")
                            .font(.footnote)
                            .foregroundStyle(.secondary)
                            .fixedSize(horizontal: false, vertical: true)
                    }
                }
                .padding(10)
                .frame(maxWidth: .infinity, alignment: .leading)
                .background(.orange.opacity(0.1), in: RoundedRectangle(cornerRadius: 10))
            }

            if let stoppedText = model.stoppedSafetyText {
                Label(stoppedText, systemImage: "exclamationmark.triangle")
                    .font(.footnote)
                    .foregroundStyle(.secondary)
                    .fixedSize(horizontal: false, vertical: true)
            }

            if model.snapshot.automaticRequestsPaused {
                HStack(spacing: 12) {
                    Text("menu.agents_paused")
                        .font(.footnote)
                        .foregroundStyle(.secondary)
                        .fixedSize(horizontal: false, vertical: true)
                    Spacer()
                    Button("menu.resume") {
                        model.resumeAutomaticRequests()
                    }
                    .buttonStyle(.borderless)
                    .font(.footnote.weight(.medium))
                    .foregroundStyle(PhinTheme.accentText)
                    .frame(minHeight: 44)
                    .contentShape(Rectangle())
                }
            }

            if let startBlockerText = model.startBlockerText {
                HStack(alignment: .top, spacing: 10) {
                    Image(systemName: "exclamationmark.triangle.fill")
                        .foregroundStyle(.orange)
                    Text(startBlockerText)
                        .font(.footnote)
                        .foregroundStyle(.secondary)
                        .fixedSize(horizontal: false, vertical: true)
                }
                .padding(10)
                .frame(maxWidth: .infinity, alignment: .leading)
                .background(.orange.opacity(0.1), in: RoundedRectangle(cornerRadius: 10))
            }

            DurationStartRow(
                selectedDuration: selectedDuration,
                isEnabled: model.snapshot.startBlocker == nil,
                selectDuration: { durationChoice = $0.rawValue },
                start: { model.startSession(selectedDuration) }
            )

            if selectedDuration == .noTimer {
                Text("menu.no_timer_limits_note")
                    .font(.footnote)
                    .foregroundStyle(.secondary)
            }

            LidGuidanceRow(model: model, setupAction: {
                model.showLidClosedSetup()
            })
        }
        .padding(18)
        .frame(width: 380)
    }
}

private struct LidClosedSetupView: View {
    @ObservedObject var model: PhinAppModel

    private enum Phase: Equatable {
        case unsupportedMacOS
        case helperApproval
        case selfTestReady
        case selfTestActive
        case selfTestPassed
        case selfTestFailed(LidSelfTestFailure)
        case silentCheck
        case ready
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 14) {
            PopoverHeader()

            HStack(alignment: .top, spacing: 12) {
                Image(systemName: "laptopcomputer")
                    .font(.system(size: 22, weight: .medium))
                    .foregroundStyle(PhinTheme.accentText)
                    .frame(width: 30)
                VStack(alignment: .leading, spacing: 5) {
                    Text("setup.lid_closed.title")
                        .font(.system(size: 21, weight: .semibold))
                    Text(introText)
                        .font(.subheadline)
                        .foregroundStyle(.secondary)
                        .fixedSize(horizontal: false, vertical: true)
                }
            }

            HStack(alignment: .top, spacing: 10) {
                Image(systemName: statusSymbolName)
                    .foregroundStyle(statusColor)
                    .frame(width: 20)
                VStack(alignment: .leading, spacing: 3) {
                    Text(statusTitle)
                        .font(.subheadline.weight(.medium))
                        .fixedSize(horizontal: false, vertical: true)
                    if let statusDetail {
                        Text(statusDetail)
                            .font(.footnote)
                            .foregroundStyle(.secondary)
                            .fixedSize(horizontal: false, vertical: true)
                    }
                }
            }
            .padding(10)
            .frame(maxWidth: .infinity, alignment: .leading)
            .background(statusColor.opacity(0.1), in: RoundedRectangle(cornerRadius: 10))

            actionButtons
        }
        .padding(18)
        .frame(width: 380)
    }

    private var phase: Phase {
        if !SystemFacts.isTestedMacOSMajorVersion() {
            return .unsupportedMacOS
        }
        switch model.lidSelfTestStage {
        case .acquiringOverride, .waitingForLidClose, .waitingForReopen, .releasingOverride:
            return .selfTestActive
        case .passed:
            return .selfTestPassed
        case .failed(let failure):
            return .selfTestFailed(failure)
        case .idle:
            break
        }
        if !helperIsReady {
            return .helperApproval
        }
        if model.silentPostUpdateCheckInProgress ||
            model.silentPostUpdateCheckFailureDetail != nil ||
            isSilentCheckNeeded {
            return .silentCheck
        }
        if case .selfTestNeeded = model.lidReadinessRequirement {
            return .selfTestReady
        }
        return .ready
    }

    private var isSilentCheckNeeded: Bool {
        if case .silentCheckNeeded = model.lidReadinessRequirement {
            return true
        }
        return false
    }

    private var helperIsReady: Bool {
        model.powerHelperServiceStatus == .enabled &&
            model.powerHelperVersion == PhinPowerHelperConstants.helperVersion &&
            model.powerHelperError == nil
    }

    private var unsupportedMacOSCopy: String {
        String(
            format: String(localized: "menu.lid_blocker.unsupported_macos"),
            SystemFacts.macOSVersionString()
        )
    }

    private var introText: String {
        switch phase {
        case .unsupportedMacOS:
            String(localized: "setup.lid_closed.lid_open_available")
        case .helperApproval:
            String(localized: "setup.lid_closed.body")
        case .selfTestReady, .selfTestActive:
            String(localized: "setup.lid_closed.self_test_body")
        case .selfTestPassed, .ready:
            String(localized: "setup.lid_closed.complete_body")
        case .selfTestFailed:
            String(localized: "setup.lid_closed.failure_body")
        case .silentCheck:
            String(localized: "setup.lid_closed.update_body")
        }
    }

    private var statusTitle: String {
        switch phase {
        case .unsupportedMacOS:
            return unsupportedMacOSCopy
        case .helperApproval:
            return helperStatusTitle
        case .selfTestReady:
            return String(localized: "setup.lid_closed.self_test_ready")
        case .selfTestActive:
            return activeSelfTestTitle
        case .selfTestPassed, .ready:
            return String(localized: "setup.lid_closed.passed")
        case .selfTestFailed:
            return String(localized: "setup.lid_closed.failed_title")
        case .silentCheck:
            if model.silentPostUpdateCheckFailureDetail != nil {
                return String(localized: "setup.lid_closed.silent_failed")
            }
            return String(localized: "setup.lid_closed.silent_checking")
        }
    }

    private var activeSelfTestTitle: String {
        switch model.lidSelfTestStage {
        case .acquiringOverride:
            String(localized: "setup.lid_closed.preparing")
        case .waitingForLidClose:
            String(localized: "setup.lid_closed.close_now")
        case .waitingForReopen:
            String(localized: "setup.lid_closed.keep_closed")
        case .releasingOverride:
            String(localized: "setup.lid_closed.restoring")
        case .idle, .passed, .failed:
            String(localized: "setup.lid_closed.preparing")
        }
    }

    private var statusDetail: String? {
        switch phase {
        case .unsupportedMacOS:
            return nil
        case .helperApproval:
            return model.powerHelperError ?? model.powerHelperDetail
        case .selfTestReady:
            if model.lidSelfTestIsBlockedByExternalDisplay {
                return String(localized: "setup.lid_closed.external_display")
            }
            if model.snapshot.lidOverrideActive {
                return String(localized: "setup.lid_closed.stop_session_first")
            }
            return nil
        case .selfTestActive:
            return nil
        case .selfTestPassed:
            return String(localized: "setup.lid_closed.ready_body")
        case .selfTestFailed(let failure):
            return failure.detail + "\n" + String(localized: "setup.lid_closed.lid_open_available")
        case .silentCheck:
            return model.silentPostUpdateCheckFailureDetail
        case .ready:
            return String(localized: "setup.lid_closed.ready_body")
        }
    }

    private var helperStatusTitle: String {
        if model.powerHelperBusy {
            return String(localized: "setup.lid_closed.checking")
        }
        switch model.powerHelperServiceStatus {
        case .enabled:
            return String(localized: model.powerHelperVersion == PhinPowerHelperConstants.helperVersion
                ? "setup.lid_closed.approved"
                : "setup.lid_closed.updating")
        case .requiresApproval:
            return String(localized: "setup.lid_closed.approval_required")
        case .notRegistered, .notFound, .unknown:
            return String(localized: "setup.lid_closed.not_ready")
        }
    }

    private var statusSymbolName: String {
        switch phase {
        case .selfTestPassed, .ready:
            "checkmark.circle.fill"
        case .selfTestFailed, .unsupportedMacOS:
            "exclamationmark.triangle.fill"
        case .silentCheck:
            model.silentPostUpdateCheckFailureDetail == nil ? "arrow.triangle.2.circlepath" : "exclamationmark.triangle.fill"
        case .selfTestActive:
            "laptopcomputer.and.arrow.down"
        case .selfTestReady:
            "play.circle"
        case .helperApproval:
            helperStatusSymbolName
        }
    }

    private var helperStatusSymbolName: String {
        switch model.powerHelperServiceStatus {
        case .enabled:
            model.powerHelperError == nil ? "checkmark.circle.fill" : "exclamationmark.triangle.fill"
        case .requiresApproval:
            "lock.shield"
        case .notRegistered, .notFound, .unknown:
            "exclamationmark.triangle.fill"
        }
    }

    private var statusColor: Color {
        switch phase {
        case .selfTestPassed, .ready:
            .green
        case .selfTestFailed, .unsupportedMacOS:
            .orange
        case .silentCheck:
            model.silentPostUpdateCheckFailureDetail == nil ? PhinTheme.accentText : .orange
        case .selfTestReady, .selfTestActive:
            PhinTheme.accentText
        case .helperApproval:
            helperStatusColor
        }
    }

    private var helperStatusColor: Color {
        switch model.powerHelperServiceStatus {
        case .enabled:
            model.powerHelperError == nil ? .green : .orange
        case .requiresApproval, .notRegistered, .notFound, .unknown:
            .orange
        }
    }

    @ViewBuilder
    private var actionButtons: some View {
        HStack(spacing: 12) {
            Button(dismissTitleKey) {
                model.dismissLidClosedSetup()
            }
            .buttonStyle(.borderless)
            .foregroundStyle(.secondary)
            .frame(minHeight: 44)
            .contentShape(Rectangle())

            if showsShareResultButton {
                Button("setup.lid_closed.share_result") {
                    model.shareLidSelfTestResult()
                }
                .buttonStyle(.borderless)
                .foregroundStyle(PhinTheme.accentText)
                .frame(minHeight: 44)
                .contentShape(Rectangle())
            }

            Spacer()

            if phase == .helperApproval, showsContinueButton {
                Button("setup.lid_closed.continue") {
                    model.continueToPowerHelperApproval()
                }
                .buttonStyle(.borderedProminent)
                .tint(PhinTheme.accent)
                .controlSize(.large)
                .frame(minHeight: 44)
                .contentShape(Rectangle())
                .disabled(model.powerHelperBusy)
            }

            if phase == .selfTestReady {
                Button("setup.lid_closed.start_self_test") {
                    model.startLidSelfTest()
                }
                .buttonStyle(.borderedProminent)
                .tint(PhinTheme.accent)
                .controlSize(.large)
                .frame(minHeight: 44)
                .contentShape(Rectangle())
                .disabled(!model.canStartLidSelfTest)
            }

            if case .selfTestFailed = phase {
                Button("setup.lid_closed.try_again") {
                    model.startLidSelfTest()
                }
                .buttonStyle(.borderedProminent)
                .tint(PhinTheme.accent)
                .controlSize(.large)
                .frame(minHeight: 44)
                .contentShape(Rectangle())
                .disabled(!model.canStartLidSelfTest)
            }

            if phase == .silentCheck, model.silentPostUpdateCheckFailureDetail != nil {
                Button("setup.lid_closed.retry_check") {
                    model.retrySilentPostUpdateCheck()
                }
                .buttonStyle(.borderedProminent)
                .tint(PhinTheme.accent)
                .controlSize(.large)
                .frame(minHeight: 44)
                .contentShape(Rectangle())
                .disabled(model.silentPostUpdateCheckInProgress)
            }
        }
    }

    private var showsShareResultButton: Bool {
        switch phase {
        case .selfTestPassed, .selfTestFailed:
            true
        case .unsupportedMacOS, .helperApproval, .selfTestReady, .selfTestActive, .silentCheck, .ready:
            false
        }
    }

    private var dismissTitleKey: LocalizedStringKey {
        switch phase {
        case .selfTestActive:
            "setup.lid_closed.cancel_test"
        case .selfTestPassed, .ready:
            "setup.lid_closed.done"
        case .unsupportedMacOS, .helperApproval, .selfTestReady, .selfTestFailed, .silentCheck:
            "setup.lid_closed.not_now"
        }
    }

    private var showsContinueButton: Bool {
        model.powerHelperServiceStatus != .enabled ||
            model.powerHelperVersion != PhinPowerHelperConstants.helperVersion ||
            model.powerHelperError != nil
    }
}

private struct DurationStartRow: View {
    let selectedDuration: PhinDurationChoice
    let isEnabled: Bool
    let selectDuration: (PhinDurationChoice) -> Void
    let start: () -> Void

    var body: some View {
        HStack(spacing: 0) {
            Button(action: start) {
                Text(startTitleKey)
                    .font(.headline)
                    .foregroundStyle(.white)
                    .frame(maxWidth: .infinity, minHeight: 44)
                    .contentShape(Rectangle())
            }
            .buttonStyle(.plain)
            .disabled(!isEnabled)

            Rectangle()
                .fill(.white.opacity(0.35))
                .frame(width: 1, height: 25)

            Menu {
                ForEach(PhinDurationChoice.allCases) { choice in
                    Button {
                        selectDuration(choice)
                    } label: {
                        if choice == selectedDuration {
                            Label(titleKey(for: choice), systemImage: "checkmark")
                        } else {
                            Text(titleKey(for: choice))
                        }
                    }
                }
            } label: {
                Image(systemName: "chevron.down")
                    .font(.system(size: 13, weight: .semibold))
                    .symbolRenderingMode(.palette)
                    .foregroundStyle(.white)
                    .frame(width: 46, height: 44)
                    .contentShape(Rectangle())
            }
            .menuIndicator(.hidden)
            .menuStyle(.borderlessButton)
            .tint(.white)
            .accessibilityLabel(Text("menu.duration.choose"))
        }
        .background(PhinTheme.accent.opacity(isEnabled ? 1 : 0.45), in: RoundedRectangle(cornerRadius: 13))
    }

    private var startTitleKey: LocalizedStringKey {
        switch selectedDuration {
        case .thirtyMinutes:
            "menu.keep_awake.30m"
        case .oneHour:
            "menu.keep_awake.hour"
        case .twoHours:
            "menu.keep_awake.2h"
        case .noTimer:
            "menu.keep_awake.no_timer"
        }
    }

    private func titleKey(for choice: PhinDurationChoice) -> LocalizedStringKey {
        switch choice {
        case .thirtyMinutes:
            "menu.duration.30m"
        case .oneHour:
            "menu.duration.1h"
        case .twoHours:
            "menu.duration.2h"
        case .noTimer:
            "menu.duration.no_timer"
        }
    }
}

private struct AwakePopoverView: View {
    @ObservedObject var model: PhinAppModel

    var body: some View {
        VStack(alignment: .leading, spacing: 14) {
            PopoverHeader()

            VStack(alignment: .leading, spacing: 4) {
                if model.snapshot.lifecycle == .starting {
                    Text("menu.starting")
                        .font(.system(size: 21, weight: .semibold))
                } else {
                    Text("menu.awake.title")
                        .font(.system(size: 21, weight: .semibold))
                }
                if model.snapshot.lifecycle == .warning, let warningText = model.awakeDetailText() {
                    WarningCallout(text: warningText)
                        .padding(.top, 6)
                } else if let detailText = model.awakeDetailText() {
                    Text(detailText)
                        .font(.subheadline.monospacedDigit())
                        .foregroundStyle(.secondary)
                        .fixedSize(horizontal: false, vertical: true)
                }
            }

            LidGuidanceRow(model: model, setupAction: {
                model.showLidClosedSetup()
            })

            HStack(spacing: 12) {
                if model.canExtendUserSession {
                    Button("menu.plus_30") {
                        model.extendThirtyMinutes()
                    }
                    .buttonStyle(.borderless)
                    .font(.subheadline.weight(.medium))
                    .foregroundStyle(PhinTheme.accentText)
                    .frame(minWidth: 64, minHeight: 44)
                    .contentShape(Rectangle())
                }

                Spacer()

                Button("menu.stop") {
                    model.stopAllSessions()
                }
                .buttonStyle(.bordered)
                .controlSize(.large)
                .frame(minWidth: 120, minHeight: 44)
                .contentShape(Rectangle())
            }
        }
        .padding(18)
        .frame(width: 380)
    }
}

private struct WarningCallout: View {
    let text: String

    var body: some View {
        HStack(alignment: .top, spacing: 10) {
            Image(systemName: "exclamationmark.triangle.fill")
                .foregroundStyle(.orange)
                .frame(width: 20)
            Text(text)
                .font(.subheadline)
                .foregroundStyle(.primary)
                .fixedSize(horizontal: false, vertical: true)
        }
        .padding(10)
        .frame(maxWidth: .infinity, alignment: .leading)
        .background(.orange.opacity(0.12), in: RoundedRectangle(cornerRadius: 10))
        .accessibilityElement(children: .combine)
    }
}

private struct LidGuidanceRow: View {
    @ObservedObject var model: PhinAppModel
    var setupAction: (() -> Void)?

    var body: some View {
        HStack(alignment: .top, spacing: 10) {
            Image(systemName: model.lidGuidanceIsPositive ? "checkmark.circle.fill" : "laptopcomputer")
                .foregroundStyle(model.lidGuidanceIsPositive ? .green : .orange)
                .frame(width: 22)
            VStack(alignment: .leading, spacing: 2) {
                Text(model.lidGuidanceTitle)
                    .font(.subheadline.weight(.medium))
                if let detail = model.lidGuidanceDetail {
                    Text(detail)
                        .font(.footnote)
                        .foregroundStyle(.secondary)
                        .fixedSize(horizontal: false, vertical: true)
                }
            }
            if model.showsLidSetupAction, let setupAction {
                Spacer(minLength: 8)
                Button("menu.lid_setup", action: setupAction)
                    .buttonStyle(.borderless)
                    .font(.footnote.weight(.medium))
                    .foregroundStyle(PhinTheme.accentText)
                    .frame(minHeight: 44)
                    .contentShape(Rectangle())
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .accessibilityElement(children: .combine)
    }
}

struct MenuBarLabelView: View {
    @ObservedObject var model: PhinAppModel

    var body: some View {
        HStack(spacing: 4) {
            Image(nsImage: MenuBarGlyph.image(
                fillLevel: model.menuBarFillLevel,
                showsDrop: model.showsMenuBarDrop
            ))
            .frame(width: 18, height: 18)

            if let countdown = model.menuBarCountdownText {
                Text(countdown)
                    .font(.system(size: 12, weight: .semibold).monospacedDigit())
                    .foregroundStyle(model.menuBarPillIsWarning ? .orange : .primary)
                    .padding(.horizontal, 5)
                    .padding(.vertical, 1)
                    .background(.primary.opacity(0.12), in: Capsule())
            }
        }
        .accessibilityElement(children: .combine)
        .accessibilityLabel(Text(model.menuBarAccessibilityText))
    }
}
