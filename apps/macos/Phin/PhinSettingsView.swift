import SwiftUI

struct PhinSettingsView: View {
    @ObservedObject var model: PhinAppModel
    #if DEBUG
    @AppStorage("phin.debugFactsPanel") private var showDebugFactsPanel = false
    #endif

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
                Picker("settings.battery_floor_open", selection: batteryFloorBinding) {
                    ForEach(Array(stride(from: 10, through: 50, by: 5)), id: \.self) { percent in
                        Text(String(format: String(localized: "settings.battery_floor.percent_format"), percent))
                            .tag(percent)
                    }
                }

                Picker("settings.heat_open", selection: heatLimitBinding) {
                    Text("settings.heat.warm").tag(PhinHeatLimitChoice.warm)
                    Text("settings.heat.hot").tag(PhinHeatLimitChoice.hot)
                    Text("settings.heat.very_hot").tag(PhinHeatLimitChoice.veryHot)
                }

                Picker("settings.battery_temperature_limit", selection: batteryTemperatureBinding) {
                    ForEach([40, 45, 50], id: \.self) { celsius in
                        Text(String(format: String(localized: "settings.temperature.celsius_format"), celsius))
                            .tag(celsius)
                    }
                }

                Picker("settings.general_cap", selection: capBinding) {
                    Text("settings.cap.4h").tag(PhinGeneralCapChoice.fourHours)
                    Text("settings.cap.8h").tag(PhinGeneralCapChoice.eightHours)
                    Text("settings.cap.12h").tag(PhinGeneralCapChoice.twelveHours)
                    Text("settings.cap.24h").tag(PhinGeneralCapChoice.twentyFourHours)
                    Text("settings.cap.none").tag(PhinGeneralCapChoice.noLimit)
                }
                if model.generalCapChoice == .noLimit {
                    Text("settings.cap.no_limit_power_note")
                        .font(.footnote)
                        .foregroundStyle(.secondary)
                }
            } header: {
                Text("settings.safety_limits")
            }

            #if DEBUG
            if showDebugFactsPanel {
                Section {
                    DebugFactsPanelView(model: model)
                } header: {
                    Text("debug.facts.title")
                }
            }
            #endif
        }
        .formStyle(.grouped)
        .frame(width: 520)
        .padding(20)
        .navigationTitle(Text("settings.title"))
    }

    private var endActionBinding: Binding<PhinEndActionPreference> {
        Binding(
            get: { model.endActionPreference },
            set: { preference in
                model.setEndActionPreference(preference)
            }
        )
    }

    private var capBinding: Binding<PhinGeneralCapChoice> {
        Binding(
            get: { model.generalCapChoice },
            set: { preference in
                model.setGeneralCapPreference(preference)
            }
        )
    }

    private var keepScreenOnBinding: Binding<Bool> {
        Binding(
            get: { model.keepScreenOn },
            set: { enabled in
                model.setKeepScreenOnPreference(enabled)
            }
        )
    }

    private var batteryFloorBinding: Binding<Int> {
        Binding(
            get: { model.lidOpenBatteryFloorPercent },
            set: { percent in
                model.setLidOpenBatteryFloorPreference(percent)
            }
        )
    }

    private var heatLimitBinding: Binding<PhinHeatLimitChoice> {
        Binding(
            get: { model.lidOpenHeatLimit },
            set: { preference in
                model.setLidOpenHeatLimitPreference(preference)
            }
        )
    }

    private var batteryTemperatureBinding: Binding<Int> {
        Binding(
            get: { model.batteryTemperatureLimitCelsius },
            set: { celsius in
                model.setBatteryTemperatureLimitPreference(celsius)
            }
        )
    }
}

#if DEBUG
private enum DebugBatteryTemperatureMode: String, CaseIterable, Identifiable {
    case real
    case missing
    case override

    var id: String { rawValue }
}

private struct DebugFactsPanelView: View {
    @ObservedObject var model: PhinAppModel
    @AppStorage("phin.debugLowBatteryEnabled") private var lowBatteryEnabled = false
    @AppStorage("phin.debugBatteryPercent") private var batteryPercent = 15
    @AppStorage("phin.debugHeatEnabled") private var heatEnabled = false
    @AppStorage("phin.debugThermalState") private var thermalState = PhinHeatLimitChoice.hot.rawValue
    @AppStorage("phin.debugBatteryTemperatureMode") private var temperatureMode = DebugBatteryTemperatureMode.real.rawValue
    @AppStorage("phin.debugBatteryTemperatureCelsius") private var batteryTemperatureCelsius = 46.0

    private var selectedThermalState: PhinHeatLimitChoice {
        PhinHeatLimitChoice(rawValue: thermalState) ?? .hot
    }

    private var selectedTemperatureMode: DebugBatteryTemperatureMode {
        DebugBatteryTemperatureMode(rawValue: temperatureMode) ?? .real
    }

    var body: some View {
        Toggle("debug.facts.low_battery", isOn: lowBatteryBinding)
        if lowBatteryEnabled {
            Stepper(
                String(format: String(localized: "settings.battery_floor.percent_format"), batteryPercent),
                value: batteryPercentBinding,
                in: 0...100
            )
        }

        Toggle("debug.facts.heat", isOn: heatBinding)
        if heatEnabled {
            Picker("debug.facts.heat_state", selection: thermalStateBinding) {
                Text("settings.heat.warm").tag(PhinHeatLimitChoice.warm)
                Text("settings.heat.hot").tag(PhinHeatLimitChoice.hot)
                Text("settings.heat.very_hot").tag(PhinHeatLimitChoice.veryHot)
            }
        }

        Picker("debug.facts.temperature_reading", selection: temperatureModeBinding) {
            Text("debug.facts.temperature.real").tag(DebugBatteryTemperatureMode.real)
            Text("debug.facts.temperature.missing").tag(DebugBatteryTemperatureMode.missing)
            Text("debug.facts.temperature.override").tag(DebugBatteryTemperatureMode.override)
        }
        if selectedTemperatureMode == .override {
            Stepper(
                String(format: String(localized: "settings.temperature.celsius_format"), Int(batteryTemperatureCelsius)),
                value: batteryTemperatureBinding,
                in: 30...60,
                step: 1
            )
        }
    }

    private var lowBatteryBinding: Binding<Bool> {
        Binding(
            get: { lowBatteryEnabled },
            set: { enabled in
                lowBatteryEnabled = enabled
                model.refreshDebugFacts()
            }
        )
    }

    private var batteryPercentBinding: Binding<Int> {
        Binding(
            get: { batteryPercent },
            set: { percent in
                batteryPercent = percent
                model.refreshDebugFacts()
            }
        )
    }

    private var heatBinding: Binding<Bool> {
        Binding(
            get: { heatEnabled },
            set: { enabled in
                heatEnabled = enabled
                model.refreshDebugFacts()
            }
        )
    }

    private var thermalStateBinding: Binding<PhinHeatLimitChoice> {
        Binding(
            get: { selectedThermalState },
            set: { state in
                thermalState = state.rawValue
                model.refreshDebugFacts()
            }
        )
    }

    private var temperatureModeBinding: Binding<DebugBatteryTemperatureMode> {
        Binding(
            get: { selectedTemperatureMode },
            set: { mode in
                temperatureMode = mode.rawValue
                model.refreshDebugFacts()
            }
        )
    }

    private var batteryTemperatureBinding: Binding<Double> {
        Binding(
            get: { batteryTemperatureCelsius },
            set: { celsius in
                batteryTemperatureCelsius = celsius
                model.refreshDebugFacts()
            }
        )
    }
}
#endif
