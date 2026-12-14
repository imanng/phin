import SwiftUI

struct WelcomePopoverView: View {
    private let accent = Color(red: 111 / 255, green: 78 / 255, blue: 55 / 255)

    var body: some View {
        VStack(alignment: .leading, spacing: 14) {
            Image(systemName: "cup.and.saucer")
                .font(.system(size: 42))
                .foregroundStyle(accent)
                .frame(maxWidth: .infinity, alignment: .center)
                .padding(.top, 6)

            Text("welcome.title")
                .font(.system(size: 25, weight: .semibold))

            Text("welcome.body")
                .font(.body)
                .foregroundStyle(.secondary)
                .fixedSize(horizontal: false, vertical: true)

            Button("menu.keep_awake.hour") {
            }
            .buttonStyle(.borderedProminent)
            .controlSize(.large)
            .tint(accent)
            .frame(maxWidth: .infinity)
        }
        .padding(18)
        .frame(width: 380)
    }
}

#Preview {
    WelcomePopoverView()
}
