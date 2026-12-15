use phin_core::{
    EndAction, EngineSettings, EngineTime, LogEntry, LogEventKind, PersistentEngineState,
    PersistentSession, SessionOwner, StopReason, ThermalState,
};
use phin_store::PhinStore;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

fn test_root(name: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    std::env::temp_dir().join(format!("phin-store-{name}-{}-{nanos}", std::process::id()))
}

#[test]
fn settings_are_versioned_validated_and_round_tripped_atomically() {
    let root = test_root("settings");
    let mut store = PhinStore::open(&root).unwrap();
    let settings = EngineSettings {
        end_action: EndAction::LockScreen,
        general_cap_seconds: Some(28_800),
        keep_screen_on: false,
        lid_open_battery_floor_percent: 30,
        lid_open_heat_limit: ThermalState::Fair,
        battery_temperature_limit_hundredths_celsius: 4_000,
    };

    store.save_settings(settings).unwrap();

    let raw = fs::read_to_string(root.join("settings.json")).unwrap();
    let json: serde_json::Value = serde_json::from_str(&raw).unwrap();
    assert_eq!(json["version"], 1);
    assert_eq!(store.load_settings().unwrap(), settings);

    fs::write(
        root.join("settings.json"),
        r#"{"version":1,"end_action":"lock_screen","general_cap_seconds":28800,"keep_screen_on":false,"lid_open_battery_floor_percent":4,"lid_open_heat_limit":"fair","battery_temperature_limit_hundredths_celsius":4000}"#,
    )
    .unwrap();
    assert_eq!(store.load_settings().unwrap(), EngineSettings::default());

    fs::write(
        root.join("settings.json"),
        r#"{"version":1,"end_action":"lock_screen","general_cap_seconds":28800,"keep_screen_on":false,"lid_open_battery_floor_percent":30,"lid_open_heat_limit":"nominal","battery_temperature_limit_hundredths_celsius":4000}"#,
    )
    .unwrap();
    assert_eq!(store.load_settings().unwrap(), EngineSettings::default());

    let _ = fs::remove_dir_all(root);
}

#[test]
fn sessions_are_versioned_and_round_tripped_with_their_boot_identity() {
    let root = test_root("sessions");
    let mut store = PhinStore::open(&root).unwrap();
    let at = EngineTime {
        continuous_ms: 1_000,
        unix_ms: 1_796_516_641_000,
    };
    let state = PersistentEngineState {
        sessions: vec![PersistentSession {
            session_id: "user-1".to_string(),
            owner: SessionOwner::User,
            owner_process: None,
            started_at: at,
            ends_at: Some(at.after_seconds(3_600)),
            keeps_display_on: true,
        }],
        awake_period_started_at: Some(at),
        grace_ends_at: None,
        last_stop: None,
        automatic_requests_paused: true,
        next_user_session_number: 2,
        next_agent_session_number: 1,
        battery_floor_warning_started_at: None,
        heat_warning_started_at: None,
        battery_temperature_since: None,
        battery_temperature_warning_started_at: None,
    };

    store.save_sessions("boot-a", &state).unwrap();

    let raw = fs::read_to_string(root.join("sessions.json")).unwrap();
    let json: serde_json::Value = serde_json::from_str(&raw).unwrap();
    assert_eq!(json["version"], 1);
    assert_eq!(
        store.load_sessions().unwrap(),
        Some(("boot-a".to_string(), state))
    );

    fs::write(root.join("sessions.json"), r#"{"version":2}"#).unwrap();
    assert_eq!(store.load_sessions().unwrap(), None);

    let _ = fs::remove_dir_all(root);
}

fn log_entry(at_unix_ms: u64, session_id: &str) -> LogEntry {
    LogEntry {
        at_unix_ms,
        kind: LogEventKind::SessionStopped,
        session_id: session_id.to_string(),
        owner: SessionOwner::User,
        reason: Some(StopReason::Timer),
        detail: Some("the session timer ended".to_string()),
        ends_at_unix_ms: Some(at_unix_ms),
    }
}

#[test]
fn history_is_jsonl_and_prunes_entries_older_than_seven_days() {
    let root = test_root("history-age");
    let store = PhinStore::open(&root).unwrap();
    let start_unix_ms = 1_796_516_641_000;
    let old = log_entry(start_unix_ms, "user-old");
    store.append_log(&old, start_unix_ms).unwrap();
    let new_unix_ms = start_unix_ms + 8 * 24 * 60 * 60 * 1_000;
    let new = log_entry(new_unix_ms, "user-new");

    store.append_log(&new, new_unix_ms).unwrap();

    let lines = fs::read_to_string(root.join("history.jsonl")).unwrap();
    assert!(!lines.contains("user-old"));
    assert!(lines.contains("user-new"));
    let entry: serde_json::Value = serde_json::from_str(lines.lines().next().unwrap()).unwrap();
    assert_eq!(entry["kind"], "session_stopped");
    assert_eq!(entry["reason"], "timer");

    let _ = fs::remove_dir_all(root);
}

#[test]
fn history_is_capped_at_one_megabyte_and_keeps_the_newest_entries() {
    let root = test_root("history-size");
    let store = PhinStore::open(&root).unwrap();
    let start_unix_ms = 1_796_516_641_000;
    let mut lines = Vec::new();
    for index in 0..8_000 {
        lines.push(
            serde_json::to_string(&log_entry(start_unix_ms + index, &format!("user-{index}")))
                .unwrap(),
        );
    }
    fs::write(
        root.join("history.jsonl"),
        format!("{}\n", lines.join("\n")),
    )
    .unwrap();
    let new = log_entry(start_unix_ms + 8_000, "user-newest");

    store.append_log(&new, start_unix_ms + 8_000).unwrap();

    let bytes = fs::metadata(root.join("history.jsonl")).unwrap().len();
    let contents = fs::read_to_string(root.join("history.jsonl")).unwrap();
    assert!(bytes <= 1_024 * 1_024, "history was {bytes} bytes");
    assert!(contents.contains("user-newest"));
    assert!(!contents.contains("user-0\""));
    assert!(contents.lines().count() < 8_001);

    let _ = fs::remove_dir_all(root);
}

#[test]
fn the_boot_session_uuid_is_available_for_same_boot_recovery() {
    let first = phin_store::boot_session_uuid().unwrap();
    let second = phin_store::boot_session_uuid().unwrap();

    assert!(!first.is_empty());
    assert_eq!(first, second);
}

fn empty_state() -> PersistentEngineState {
    PersistentEngineState {
        sessions: Vec::new(),
        awake_period_started_at: None,
        grace_ends_at: None,
        last_stop: None,
        automatic_requests_paused: false,
        next_user_session_number: 1,
        next_agent_session_number: 1,
        battery_floor_warning_started_at: None,
        heat_warning_started_at: None,
        battery_temperature_since: None,
        battery_temperature_warning_started_at: None,
    }
}

#[test]
fn store_files_are_private_and_do_not_leave_temporary_files() {
    let root = test_root("permissions");
    let mut store = PhinStore::open(&root).unwrap();
    store.save_settings(EngineSettings::default()).unwrap();
    store.save_sessions("boot-a", &empty_state()).unwrap();
    store
        .append_log(&log_entry(1_796_516_641_000, "user-1"), 1_796_516_641_000)
        .unwrap();

    assert_eq!(
        fs::metadata(&root).unwrap().permissions().mode() & 0o777,
        0o700
    );
    for file in ["settings.json", "sessions.json", "history.jsonl"] {
        assert_eq!(
            fs::metadata(root.join(file)).unwrap().permissions().mode() & 0o777,
            0o600,
            "{file} was not private"
        );
    }
    for entry in fs::read_dir(&root).unwrap() {
        assert!(
            !entry
                .unwrap()
                .file_name()
                .to_string_lossy()
                .contains(".tmp-")
        );
    }

    let _ = fs::remove_dir_all(root);
}
