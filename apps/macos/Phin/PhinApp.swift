import SwiftUI

@main
struct PhinApp: App {
    @StateObject private var model = PhinAppModel()

    var body: some Scene {
        MenuBarExtra {
            PhinPopoverView(model: model)
        } label: {
            MenuBarLabelView(model: model)
        }
        .menuBarExtraStyle(.window)

        Settings {
            PhinSettingsView(model: model)
        }
    }
}
