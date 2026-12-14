import SwiftUI

struct PhinSettingsView: View {
    @ObservedObject var model: PhinAppModel
    @AppStorage("phin.endAction") private var endAction = PhinEndActionPreference.sleepAsUsual.rawValue
    @AppStorage("phin.generalCapChoice") private var generalCap = PhinGeneralCapChoice.twelveHours.rawValue
    @AppStorage("phin.keepScreenOn") private var keepScreenOn = true

    private var selectedEndAction: PhinEndActionPreference {
        PhinEndActionPreference(rawValue: endAction) ?? .sleepAsUsual
    }

    private var selectedCap: PhinGeneralCapChoice {
        PhinGeneralCapChoice(rawValue: generalCap) ?? .twelveHours
    }

    var body: some View {
        Form {
            Section {
                Picker("settings.end_action", selection: endActionBinding) {
                    Text("settings.end_action.sleep_as_usual").tag(PhinEndActionPreference.sleepAsUsual)
                    Text("settings.end_action.lock_screen").tag(PhinEndActionPreference.lockScreen)
                    Text("settings.end_action.sleep_now").tag(PhinEndActionPreference.sleepNow)
                }

                Toggle("settings.keep_screen_on", isOn: keepScreenOnBinding)
                    .tint(PhinTheme.accent)
                Text("settings.keep_screen_on.detail")
                    .font(.footnote)
                    .foregroundStyle(.secondary)
            } header: {
                Text("settings.app_behavior")
            }

            Section {
                Picker("settings.general_cap", selection: capBinding) {
                    Text("settings.cap.4h").tag(PhinGeneralCapChoice.fourHours)
                    Text("settings.cap.8h").tag(PhinGeneralCapChoice.eightHours)
                    Text("settings.cap.12h").tag(PhinGeneralCapChoice.twelveHours)
                    Text("settings.cap.24h").tag(PhinGeneralCapChoice.twentyFourHours)
                    Text("settings.cap.none").tag(PhinGeneralCapChoice.noLimit)
                }
                if selectedCap == .noLimit {
                    Text("settings.cap.no_limit_power_note")
                        .font(.footnote)
                        .foregroundStyle(.secondary)
                }
            } header: {
                Text("settings.safety_limits")
            }
        }
        .formStyle(.grouped)
        .frame(width: 520)
        .padding(20)
        .navigationTitle(Text("settings.title"))
    }

    private var endActionBinding: Binding<PhinEndActionPreference> {
        Binding(
            get: { selectedEndAction },
            set: { preference in
                endAction = preference.rawValue
                model.setEndActionPreference(preference)
            }
        )
    }

    private var capBinding: Binding<PhinGeneralCapChoice> {
        Binding(
            get: { selectedCap },
            set: { preference in
                generalCap = preference.rawValue
                model.setGeneralCapPreference(preference)
            }
        )
    }

    private var keepScreenOnBinding: Binding<Bool> {
        Binding(
            get: { keepScreenOn },
            set: { enabled in
                keepScreenOn = enabled
                model.setKeepScreenOnPreference(enabled)
            }
        )
    }
}
