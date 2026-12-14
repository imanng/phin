import SwiftUI

struct PhinPopoverView: View {
    @ObservedObject var model: PhinAppModel
    @AppStorage("phin.hasStartedFirstSession") private var hasStartedFirstSession = false

    var body: some View {
        Group {
            switch model.snapshot.lifecycle {
            case .starting, .active:
                AwakePopoverView(model: model)
            case .idle:
                if hasStartedFirstSession {
                    MenuOffPopoverView(model: model)
                } else {
                    WelcomePopoverView {
                        hasStartedFirstSession = true
                        model.startOneHour()
                    }
                }
            }
        }
    }
}

private struct MenuOffPopoverView: View {
    @ObservedObject var model: PhinAppModel

    var body: some View {
        VStack(alignment: .leading, spacing: 14) {
            HStack(spacing: 10) {
                Image(systemName: "cup.and.saucer")
                    .font(.system(size: 24))
                    .foregroundStyle(PhinTheme.accent)
                Text("Phin")
                    .font(.system(size: 18, weight: .semibold))
            }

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

            Button("menu.keep_awake.hour") {
                model.startOneHour()
            }
            .buttonStyle(.borderedProminent)
            .controlSize(.large)
            .tint(PhinTheme.accent)
            .frame(maxWidth: .infinity)

            LidGuidanceRow()
        }
        .padding(18)
        .frame(width: 380)
    }
}

private struct AwakePopoverView: View {
    @ObservedObject var model: PhinAppModel

    var body: some View {
        VStack(alignment: .leading, spacing: 14) {
            HStack(spacing: 10) {
                Image(systemName: "cup.and.saucer.fill")
                    .font(.system(size: 24))
                    .foregroundStyle(PhinTheme.accent)
                VStack(alignment: .leading, spacing: 2) {
                    if model.snapshot.lifecycle == .active {
                        Text("menu.awake.title")
                            .font(.system(size: 21, weight: .semibold))
                    } else {
                        Text("menu.starting")
                            .font(.system(size: 21, weight: .semibold))
                    }
                    if model.snapshot.lifecycle == .active, let remainingText = model.remainingText() {
                        Text(remainingText)
                            .font(.subheadline.monospacedDigit())
                            .foregroundStyle(.secondary)
                    }
                }
            }

            LidGuidanceRow()

            Button("menu.stop") {
                model.stopAllSessions()
            }
            .buttonStyle(.bordered)
            .controlSize(.large)
            .frame(maxWidth: .infinity)
        }
        .padding(18)
        .frame(width: 380)
    }
}

private struct LidGuidanceRow: View {
    var body: some View {
        HStack(alignment: .top, spacing: 10) {
            Image(systemName: "laptopcomputer")
                .foregroundStyle(.orange)
                .frame(width: 22)
            VStack(alignment: .leading, spacing: 2) {
                Text("menu.keep_lid_open")
                    .font(.subheadline.weight(.medium))
                Text("menu.lid_not_setup")
                    .font(.footnote)
                    .foregroundStyle(.secondary)
                    .fixedSize(horizontal: false, vertical: true)
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
    }
}

struct MenuBarLabelView: View {
    @ObservedObject var model: PhinAppModel

    var body: some View {
        HStack(spacing: 4) {
            Image(nsImage: MenuBarGlyph.image(
                fillLevel: model.menuBarFillLevel,
                showsDrop: model.isBrewing
            ))
            .frame(width: 18, height: 18)

            if let countdown = model.menuBarCountdownText {
                Text(countdown)
                    .font(.system(size: 12, weight: .semibold).monospacedDigit())
                    .padding(.horizontal, 5)
                    .padding(.vertical, 1)
                    .background(.primary.opacity(0.12), in: Capsule())
            }
        }
        .accessibilityElement(children: .combine)
        .accessibilityLabel(Text("menu.bar_accessibility"))
    }
}
