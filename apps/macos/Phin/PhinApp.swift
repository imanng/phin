import SwiftUI

@main
struct PhinApp: App {
    var body: some Scene {
        MenuBarExtra {
            WelcomePopoverView()
        } label: {
            Image(systemName: "cup.and.saucer")
                .accessibilityLabel(Text("menu.bar_accessibility"))
        }
        .menuBarExtraStyle(.window)
    }
}
