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
                VStack(alignment: .leading, spacing: 4) {
                    Text(model.lidGuidanceTitle)
                        .font(.subheadline.weight(.medium))
                    if let detail = model.lidGuidanceDetail {
                        Text(detail)
                            .font(.footnote)
                            .foregroundStyle(.secondary)
                            .fixedSize(horizontal: false, vertical: true)
                    }
                }

                Toggle("settings.keep_awake_lid_closed", isOn: keepAwakeWithLidClosedBinding)
                    .tint(PhinTheme.accent)
                Toggle("settings.turn_off_screen_lock", isOn: turnOffScreenAndLockBinding)
                    .tint(PhinTheme.accent)
                Text("settings.turn_off_screen_lock.detail")
                    .font(.footnote)
                    .foregroundStyle(.secondary)
                Toggle("settings.lid_closed_only_plugged_in", isOn: lidClosedOnlyWhenPluggedInBinding)
                    .tint(PhinTheme.accent)
                Toggle("settings.use_low_power_battery", isOn: useLowPowerModeOnBatteryBinding)
                    .tint(PhinTheme.accent)
                Text("settings.use_low_power_battery.detail")
                    .font(.footnote)
                    .foregroundStyle(.secondary)
            } header: {
                Text("settings.lid_closed")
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

                Picker("settings.battery_floor_closed", selection: lidClosedBatteryFloorBinding) {
                    ForEach([20, 30, 40, 50], id: \.self) { percent in
                        Text(String(format: String(localized: "settings.battery_floor.percent_format"), percent))
                            .tag(percent)
                    }
                }

                Picker("settings.heat_closed", selection: lidClosedHeatLimitBinding) {
                    Text("settings.heat.warm").tag(PhinHeatLimitChoice.warm)
                    Text("settings.heat.hot").tag(PhinHeatLimitChoice.hot)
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

                Picker("settings.lid_closed_battery_cap", selection: lidClosedBatteryCapBinding) {
                    Text("settings.cap.1h").tag(PhinLidClosedBatteryCapChoice.oneHour)
                    Text("settings.cap.2h").tag(PhinLidClosedBatteryCapChoice.twoHours)
                    Text("settings.cap.4h").tag(PhinLidClosedBatteryCapChoice.fourHours)
                }
            } header: {
                Text("settings.safety_limits")
            }

            Section {
                Toggle("settings.let_agents_lid_closed", isOn: letAgentsUseLidClosedBinding)
                    .tint(PhinTheme.accent)
                Text("settings.let_agents_lid_closed.detail")
                    .font(.footnote)
                    .foregroundStyle(.secondary)
            } header: {
                Text("settings.agent_requests")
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

    private var keepAwakeWithLidClosedBinding: Binding<Bool> {
        Binding(
            get: { model.keepAwakeWithLidClosed },
            set: { enabled in
                model.setKeepAwakeWithLidClosedPreference(enabled)
            }
        )
    }

    private var turnOffScreenAndLockBinding: Binding<Bool> {
        Binding(
            get: { model.turnOffScreenAndLock },
            set: { enabled in
                model.setTurnOffScreenAndLockPreference(enabled)
            }
        )
    }

    private var lidClosedOnlyWhenPluggedInBinding: Binding<Bool> {
        Binding(
            get: { model.lidClosedOnlyWhenPluggedIn },
            set: { enabled in
                model.setLidClosedOnlyWhenPluggedInPreference(enabled)
            }
        )
    }

    private var lidClosedBatteryFloorBinding: Binding<Int> {
        Binding(
            get: { model.lidClosedBatteryFloorPercent },
            set: { percent in
                model.setLidClosedBatteryFloorPreference(percent)
            }
        )
    }

    private var lidClosedHeatLimitBinding: Binding<PhinHeatLimitChoice> {
        Binding(
            get: { model.lidClosedHeatLimit },
            set: { preference in
                model.setLidClosedHeatLimitPreference(preference)
            }
        )
    }

    private var lidClosedBatteryCapBinding: Binding<PhinLidClosedBatteryCapChoice> {
        Binding(
            get: { model.lidClosedBatteryCapChoice },
            set: { preference in
                model.setLidClosedBatteryCapPreference(preference)
            }
        )
    }

    private var useLowPowerModeOnBatteryBinding: Binding<Bool> {
        Binding(
            get: { model.useLowPowerModeOnBattery },
            set: { enabled in
                model.setUseLowPowerModeOnBatteryPreference(enabled)
            }
        )
    }

    private var letAgentsUseLidClosedBinding: Binding<Bool> {
        Binding(
            get: { model.letAgentsUseLidClosed },
            set: { enabled in
                model.setLetAgentsUseLidClosedPreference(enabled)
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
