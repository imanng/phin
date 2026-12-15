import SwiftUI

struct WelcomePopoverView: View {
    let startBlockerText: String?
    let startAction: () -> Void

    var body: some View {
        VStack(alignment: .leading, spacing: 14) {
            PhinBrandMark(size: 48)
                .frame(maxWidth: .infinity, alignment: .center)
                .padding(.top, 6)

            Text("welcome.title")
                .font(.system(size: 25, weight: .semibold))

            Text("welcome.body")
                .font(.body)
                .foregroundStyle(.secondary)
                .fixedSize(horizontal: false, vertical: true)

            if let startBlockerText {
                Label(startBlockerText, systemImage: "exclamationmark.triangle.fill")
                    .font(.footnote)
                    .foregroundStyle(.orange)
                    .fixedSize(horizontal: false, vertical: true)
            }

            Button("menu.keep_awake.hour", action: startAction)
                .buttonStyle(.borderedProminent)
                .controlSize(.large)
                .tint(PhinTheme.accent)
                .frame(maxWidth: .infinity)
                .disabled(startBlockerText != nil)
        }
        .padding(18)
        .frame(width: 380)
    }
}

#Preview {
    WelcomePopoverView(startBlockerText: nil, startAction: {})
}
