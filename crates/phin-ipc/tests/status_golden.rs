use phin_core::{EngineEffect, EngineTime, PhinEngine, PowerSource};

const START_UNIX_MS: u64 = 1_796_516_640_000;

fn at(continuous_ms: u64, unix_ms: u64) -> EngineTime {
    EngineTime {
        continuous_ms,
        unix_ms,
    }
}

fn starting_engine() -> PhinEngine {
    let mut engine = PhinEngine::new();
    engine.start_user_session(Some(3_600), at(1_000, START_UNIX_MS));
    engine
}

fn eligible_lid_facts() -> phin_core::LidEligibilityFacts {
    phin_core::LidEligibilityFacts {
        apple_silicon_macbook: true,
        tested_macos_major: true,
        self_test_passed: true,
        helper_approved: true,
        post_update_check_complete: true,
        active_desktop_session: true,
    }
}

fn prepare_lid_facts(engine: &mut PhinEngine, at: EngineTime) {
    engine.lid_state_changed(false, at);
    engine.power_facts_changed(PowerSource::PowerAdapter, Some(90), at);
    engine.thermal_state_changed(phin_core::ThermalState::Nominal, at);
    engine.external_display_changed(false, at);
    engine.lid_eligibility_facts_changed(eligible_lid_facts(), at);
}

fn start_with_lid_override(engine: &mut PhinEngine, start: EngineTime) {
    prepare_lid_facts(engine, start);
    let effects = engine
        .start_user_session_with_lid_mode(
            Some(3_600),
            phin_core::LidModeRequest::Inherit,
            at(1_000, START_UNIX_MS),
        )
        .expect("inherited lid mode should start");
    let EngineEffect::CreateIdleSleepAssertion { effect_id, .. } = effects[0] else {
        panic!("expected an assertion creation effect");
    };
    engine.idle_assertion_applied(effect_id, 42, at(1_500, START_UNIX_MS + 500));
    let acquire_effect_id = effects
        .iter()
        .find_map(|effect| {
            if let EngineEffect::AcquireLidOverride { effect_id } = effect {
                Some(*effect_id)
            } else {
                None
            }
        })
        .expect("expected a lid override acquire effect");
    engine.lid_override_acquired(acquire_effect_id, at(2_000, START_UNIX_MS + 1_000));
}

#[test]
fn an_active_lid_override_is_reported_in_json_and_human_status() {
    let mut engine = PhinEngine::new();
    start_with_lid_override(&mut engine, at(0, START_UNIX_MS));

    let report = phin_ipc::status_report(&engine);

    assert!(report.lid_closed);
    assert_eq!(report.lid_blocker, None);
    assert!(!report.external_display);
    assert!(
        phin_ipc::format_human_report(&report, START_UNIX_MS)
            .lines()
            .any(|line| line == "You can close the lid")
    );
}

#[test]
fn a_lid_fallback_reports_the_blocker_reason_and_detail() {
    let mut engine = PhinEngine::new();
    prepare_lid_facts(&mut engine, at(0, START_UNIX_MS));
    engine.lid_eligibility_facts_changed(
        phin_core::LidEligibilityFacts {
            helper_approved: false,
            ..eligible_lid_facts()
        },
        at(0, START_UNIX_MS),
    );
    let effects = engine
        .start_user_session_with_lid_mode(
            Some(3_600),
            phin_core::LidModeRequest::Inherit,
            at(1_000, START_UNIX_MS),
        )
        .expect("inherited lid mode should fall back");
    let EngineEffect::CreateIdleSleepAssertion { effect_id, .. } = effects[0] else {
        panic!("expected an assertion creation effect");
    };
    engine.idle_assertion_applied(effect_id, 42, at(1_500, START_UNIX_MS + 500));

    let report = phin_ipc::status_report(&engine);
    let blocker = report.lid_blocker.as_ref().expect("expected a lid blocker");

    assert!(!report.lid_closed);
    assert_eq!(blocker.reason, "helper_not_approved");
    assert_eq!(blocker.detail, "the power helper isn't approved");
    assert!(
        phin_ipc::format_human_report(&report, START_UNIX_MS)
            .lines()
            .any(|line| line == "Keep the lid open")
    );
}

#[test]
fn an_incomplete_post_update_check_is_reported_in_status_json() {
    let mut engine = PhinEngine::new();
    engine.lid_state_changed(false, at(0, START_UNIX_MS));
    engine.power_facts_changed(PowerSource::PowerAdapter, Some(90), at(0, START_UNIX_MS));
    engine.thermal_state_changed(phin_core::ThermalState::Nominal, at(0, START_UNIX_MS));
    engine.external_display_changed(false, at(0, START_UNIX_MS));
    engine.lid_eligibility_facts_changed(
        phin_core::LidEligibilityFacts {
            post_update_check_complete: false,
            ..eligible_lid_facts()
        },
        at(0, START_UNIX_MS),
    );
    let effects = engine
        .start_user_session_with_lid_mode(
            Some(3_600),
            phin_core::LidModeRequest::Inherit,
            at(1_000, START_UNIX_MS),
        )
        .expect("inherited lid mode should fall back");
    let EngineEffect::CreateIdleSleepAssertion { effect_id, .. } = effects[0] else {
        panic!("expected an assertion creation effect");
    };
    engine.idle_assertion_applied(effect_id, 42, at(1_500, START_UNIX_MS + 500));

    let report = phin_ipc::status_report(&engine);
    let blocker = report.lid_blocker.as_ref().expect("expected a lid blocker");

    assert!(!report.lid_closed);
    assert_eq!(blocker.reason, "post_update_check");
    assert_eq!(
        blocker.detail,
        "Phin is checking lid-closed mode after this macOS update"
    );
}

#[test]
fn an_external_display_is_reported_in_status_json() {
    let mut engine = PhinEngine::new();
    start_with_lid_override(&mut engine, at(0, START_UNIX_MS));
    engine.external_display_changed(true, at(3_000, START_UNIX_MS + 2_000));

    let report = phin_ipc::status_report(&engine);

    assert!(report.external_display);
    assert!(!report.lid_closed);
    assert_eq!(
        report.lid_blocker.map(|blocker| blocker.reason),
        Some("external_display".to_string())
    );
}

#[test]
fn untimed_status_json_shape_and_human_output_match_goldens() {
    let mut engine = PhinEngine::new();
    engine.set_general_cap(None, at(0, START_UNIX_MS));
    engine.power_source_changed(PowerSource::PowerAdapter, at(0, START_UNIX_MS));
    engine.lid_state_changed(false, at(0, START_UNIX_MS));
    let effects = engine.start_user_session(None, at(1_000, START_UNIX_MS));
    let EngineEffect::CreateIdleSleepAssertion { effect_id, .. } = effects[0] else {
        panic!("expected an assertion creation effect");
    };
    engine.idle_assertion_applied(effect_id, 42, at(1_500, START_UNIX_MS + 500));

    let report = phin_ipc::status_report(&engine);

    assert_eq!(report.sessions[0].ends_at, None);
    assert_eq!(report.cap_ends_at, None);
    assert_eq!(
        phin_ipc::format_human_report(&report, START_UNIX_MS),
        include_str!("golden/status_untimed.txt")
    );
}

#[test]
fn capped_untimed_human_output_uses_the_latest_stop_copy() {
    let mut engine = PhinEngine::new();
    engine.lid_state_changed(false, at(0, START_UNIX_MS));
    let effects = engine.start_user_session(None, at(1_000, START_UNIX_MS));
    let EngineEffect::CreateIdleSleepAssertion { effect_id, .. } = effects[0] else {
        panic!("expected an assertion creation effect");
    };
    engine.idle_assertion_applied(effect_id, 42, at(1_500, START_UNIX_MS + 500));

    let report = phin_ipc::status_report(&engine);
    let output = phin_ipc::format_human_report(&report, START_UNIX_MS);

    assert!(report.cap_ends_at.is_some());
    assert!(
        output
            .lines()
            .any(|line| line.starts_with("Stops by ") && line.ends_with(" at the latest")),
        "unexpected output: {output}"
    );
}

#[test]
fn grace_status_json_shape_and_human_output_match_goldens() {
    let mut engine = PhinEngine::new();
    let effects = engine.start_user_session(Some(60), at(1_000, START_UNIX_MS));
    let EngineEffect::CreateIdleSleepAssertion { effect_id, .. } = effects[0] else {
        panic!("expected an assertion creation effect");
    };
    engine.idle_assertion_applied(effect_id, 42, at(1_500, START_UNIX_MS + 500));
    engine.tick(at(61_000, START_UNIX_MS + 60_000));

    let report = phin_ipc::status_report(&engine);

    assert!(report.awake);
    assert!(report.sessions.is_empty());
    assert_eq!(
        report.grace_ends_at.as_deref(),
        Some("2026-12-06T00:28:00Z")
    );
    assert_eq!(
        phin_ipc::format_human_report(&report, START_UNIX_MS + 60_000),
        include_str!("golden/status_grace.txt")
    );
}

#[test]
fn cap_warning_json_shape_and_human_output_match_goldens() {
    let mut engine = PhinEngine::new();
    engine.set_general_cap(Some(3_600), at(0, START_UNIX_MS));
    let effects = engine.start_user_session(Some(3_600), at(1_000, START_UNIX_MS));
    let EngineEffect::CreateIdleSleepAssertion { effect_id, .. } = effects[0] else {
        panic!("expected an assertion creation effect");
    };
    engine.idle_assertion_applied(effect_id, 42, at(1_500, START_UNIX_MS + 500));
    engine.tick(at(3_541_000, START_UNIX_MS + 3_540_000));

    let report = phin_ipc::status_report(&engine);
    let stopping = report.stopping.as_ref().expect("expected a cap warning");

    assert_eq!(stopping.in_s, 60);
    assert_eq!(stopping.reason, "max_time");
    assert_eq!(
        phin_ipc::format_human_report(&report, START_UNIX_MS + 3_540_000),
        include_str!("golden/status_cap_warning.txt")
    );
}

#[test]
fn battery_warning_json_shape_and_human_output_match_goldens() {
    let mut engine = PhinEngine::new();
    engine.power_facts_changed(PowerSource::Battery, Some(64), at(0, START_UNIX_MS));
    engine.thermal_state_changed(phin_core::ThermalState::Nominal, at(0, START_UNIX_MS));
    engine.low_power_mode_changed(true, at(0, START_UNIX_MS));
    engine.battery_temperature_changed(Some(3_140), at(0, START_UNIX_MS));
    let effects = engine.start_user_session(Some(3_600), at(1_000, START_UNIX_MS));
    let EngineEffect::CreateIdleSleepAssertion { effect_id, .. } = effects[0] else {
        panic!("expected an assertion creation effect");
    };
    engine.idle_assertion_applied(effect_id, 42, at(1_500, START_UNIX_MS + 500));
    engine.power_facts_changed(
        PowerSource::Battery,
        Some(20),
        at(10_000, START_UNIX_MS + 9_000),
    );

    let report = phin_ipc::status_report(&engine);
    let stopping = report
        .stopping
        .as_ref()
        .expect("expected a battery warning");

    assert_eq!(stopping.in_s, 60);
    assert_eq!(stopping.reason, "battery_floor");
    assert_eq!(stopping.detail, "battery at 20%, your limit");
    assert_eq!(report.power.source, "battery");
    assert_eq!(report.power.percent, Some(20));
    assert_eq!(report.power.battery_temp_c, Some(31.4));
    assert!(report.power.low_power_mode);
    assert_eq!(report.thermal, "nominal");
    assert_eq!(
        phin_ipc::format_human_report(&report, START_UNIX_MS + 9_000),
        include_str!("golden/status_battery_warning.txt")
    );
}

#[test]
fn battery_stop_is_reported_as_last_stop_without_grace() {
    let mut engine = PhinEngine::new();
    engine.power_facts_changed(PowerSource::Battery, Some(64), at(0, START_UNIX_MS));
    let effects = engine.start_user_session(Some(3_600), at(1_000, START_UNIX_MS));
    let EngineEffect::CreateIdleSleepAssertion { effect_id, .. } = effects[0] else {
        panic!("expected an assertion creation effect");
    };
    engine.idle_assertion_applied(effect_id, 42, at(1_500, START_UNIX_MS + 500));
    engine.power_facts_changed(
        PowerSource::Battery,
        Some(20),
        at(10_000, START_UNIX_MS + 9_000),
    );
    engine.tick(at(70_000, START_UNIX_MS + 69_000));

    let report = phin_ipc::status_report(&engine);
    let last_stop = report.last_stop.as_ref().expect("expected a battery stop");

    assert!(!report.awake);
    assert_eq!(report.grace_ends_at, None);
    assert_eq!(last_stop.reason, "battery_floor");
    assert_eq!(last_stop.detail, "battery at 20%, your limit");
}

#[test]
fn heat_and_battery_temperature_warnings_use_their_reason_copy() {
    let mut heat_engine = PhinEngine::new();
    let effects = heat_engine.start_user_session(Some(3_600), at(1_000, START_UNIX_MS));
    let EngineEffect::CreateIdleSleepAssertion { effect_id, .. } = effects[0] else {
        panic!("expected an assertion creation effect");
    };
    heat_engine.idle_assertion_applied(effect_id, 42, at(1_500, START_UNIX_MS + 500));
    heat_engine.thermal_state_changed(
        phin_core::ThermalState::Serious,
        at(10_000, START_UNIX_MS + 9_000),
    );
    let heat_report = phin_ipc::status_report(&heat_engine);
    let heat_output = phin_ipc::format_human_report(&heat_report, START_UNIX_MS + 9_000);
    assert!(
        heat_output.contains(
            "Phin will stop in 1 minute. Your Mac is hot. Let it cool down to keep going."
        ),
        "unexpected heat output: {heat_output}"
    );
    assert_eq!(heat_report.thermal, "serious");

    let mut temperature_engine = PhinEngine::new();
    let effects = temperature_engine.start_user_session(Some(3_600), at(1_000, START_UNIX_MS));
    let EngineEffect::CreateIdleSleepAssertion { effect_id, .. } = effects[0] else {
        panic!("expected an assertion creation effect");
    };
    temperature_engine.idle_assertion_applied(effect_id, 42, at(1_500, START_UNIX_MS + 500));
    temperature_engine.battery_temperature_changed(Some(4_600), at(10_000, START_UNIX_MS + 9_000));
    temperature_engine.tick(at(190_000, START_UNIX_MS + 189_000));
    let temperature_report = phin_ipc::status_report(&temperature_engine);
    let temperature_output =
        phin_ipc::format_human_report(&temperature_report, START_UNIX_MS + 189_000);
    assert!(
        temperature_output.contains(
            "Phin will stop in 1 minute. The battery is too hot. Let it cool down to keep going."
        ),
        "unexpected temperature output: {temperature_output}"
    );
    assert_eq!(temperature_report.power.battery_temp_c, Some(46.0));
}

#[test]
fn stop_keeping_awake_reports_the_automatic_request_pause() {
    let mut engine = PhinEngine::new();
    let effects = engine.start_user_session(Some(3_600), at(1_000, START_UNIX_MS));
    let EngineEffect::CreateIdleSleepAssertion { effect_id, .. } = effects[0] else {
        panic!("expected an assertion creation effect");
    };
    engine.idle_assertion_applied(effect_id, 42, at(1_500, START_UNIX_MS + 500));
    engine.stop_all_sessions(at(61_000, START_UNIX_MS + 60_000));

    let report = phin_ipc::status_report(&engine);
    let json = serde_json::to_string(&report).unwrap();

    assert!(report.agents_paused);
    assert!(json.contains("\"agents_paused\":true"));
    assert!(
        phin_ipc::format_human_report(&report, START_UNIX_MS + 60_000)
            .contains("Agents paused until your Mac sleeps")
    );
}

#[test]
fn a_real_sleep_stop_uses_the_spec_json_reason() {
    let mut engine = PhinEngine::new();
    let effects = engine.start_user_session(Some(3_600), at(1_000, START_UNIX_MS));
    let EngineEffect::CreateIdleSleepAssertion { effect_id, .. } = effects[0] else {
        panic!("expected an assertion creation effect");
    };
    engine.idle_assertion_applied(effect_id, 42, at(1_500, START_UNIX_MS + 500));
    engine.system_sleep_occurred(at(61_000, START_UNIX_MS + 60_000), &[]);

    let report = phin_ipc::status_report(&engine);
    let json = serde_json::to_string(&report).unwrap();

    assert_eq!(
        report.last_stop.map(|last_stop| last_stop.reason),
        Some("mac_slept".to_string())
    );
    assert!(json.contains("\"reason\":\"mac_slept\""));
}

#[test]
fn idle_status_json_matches_golden() {
    let engine = PhinEngine::new();

    let report = phin_ipc::status_report(&engine);

    assert_eq!(
        serde_json::to_string(&report).unwrap(),
        include_str!("golden/status_idle.json").trim_end()
    );
}

#[test]
fn starting_human_status_matches_golden() {
    let engine = starting_engine();

    let report = phin_ipc::status_report(&engine);

    assert_eq!(
        phin_ipc::format_human_report(&report, START_UNIX_MS),
        include_str!("golden/status_starting.txt")
    );
}

#[test]
fn active_status_json_and_human_output_match_goldens() {
    let mut engine = PhinEngine::new();
    let effects = engine.start_user_session(Some(3_600), at(1_000, START_UNIX_MS));
    let EngineEffect::CreateIdleSleepAssertion { effect_id, .. } = effects[0] else {
        panic!("expected an assertion creation effect");
    };
    engine.idle_assertion_applied(effect_id, 42, at(1_500, START_UNIX_MS + 500));

    let report = phin_ipc::status_report(&engine);

    assert_eq!(
        serde_json::to_string(&report).unwrap(),
        include_str!("golden/status_active.json").trim_end()
    );
    assert_eq!(
        phin_ipc::format_human_report(&report, START_UNIX_MS),
        include_str!("golden/status_active.txt")
    );
}

#[test]
fn human_time_left_rounds_subminute_time_up_to_one_minute() {
    let mut engine = PhinEngine::new();
    let effects = engine.start_user_session(Some(3_600), at(1_000, START_UNIX_MS));
    let EngineEffect::CreateIdleSleepAssertion { effect_id, .. } = effects[0] else {
        panic!("expected an assertion creation effect");
    };
    engine.idle_assertion_applied(effect_id, 42, at(1_500, START_UNIX_MS + 500));
    let report = phin_ipc::status_report(&engine);

    let output = phin_ipc::format_human_report(&report, START_UNIX_MS + 3_570_000);

    assert!(output.contains("0h 1m left"), "unexpected output: {output}");
}

#[test]
fn idle_human_status_matches_golden() {
    let engine = PhinEngine::new();

    let report = phin_ipc::status_report(&engine);

    assert_eq!(
        phin_ipc::format_human_report(&report, START_UNIX_MS),
        include_str!("golden/status_idle.txt")
    );
}

#[test]
fn status_end_time_formats_leap_day_correctly() {
    let mut engine = PhinEngine::new();
    engine.start_user_session(Some(3_600), at(1_000, 951_778_800_000));

    let report = phin_ipc::status_report(&engine);

    assert_eq!(
        report.sessions[0].ends_at.as_deref(),
        Some("2000-02-29T00:00:00Z")
    );
}
