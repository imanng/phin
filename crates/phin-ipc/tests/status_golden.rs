use phin_core::{EngineEffect, PhinEngine};

const START_UNIX_MS: u64 = 1_796_516_640_000;

fn starting_engine() -> PhinEngine {
    let mut engine = PhinEngine::new();
    engine.start_user_session(3_600, 1_000, START_UNIX_MS);
    engine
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
    let effects = engine.start_user_session(3_600, 1_000, START_UNIX_MS);
    let EngineEffect::CreateIdleSleepAssertion { effect_id, .. } = effects[0] else {
        panic!("expected an assertion creation effect");
    };
    engine.idle_assertion_applied(effect_id, 42, 1_500);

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
    let effects = engine.start_user_session(3_600, 1_000, START_UNIX_MS);
    let EngineEffect::CreateIdleSleepAssertion { effect_id, .. } = effects[0] else {
        panic!("expected an assertion creation effect");
    };
    engine.idle_assertion_applied(effect_id, 42, 1_500);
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
    engine.start_user_session(3_600, 1_000, 951_778_800_000);

    let report = phin_ipc::status_report(&engine);

    assert_eq!(report.sessions[0].ends_at, "2000-02-29T00:00:00Z");
}
