use std::fs::File;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use phin_core::{EngineTime, PhinEngine};

static NEXT_TEMP_ID: AtomicU64 = AtomicU64::new(0);

fn at(continuous_ms: u64, unix_ms: u64) -> EngineTime {
    EngineTime {
        continuous_ms,
        unix_ms,
    }
}

fn temp_socket_path() -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let id = NEXT_TEMP_ID.fetch_add(1, Ordering::Relaxed);
    PathBuf::from("/tmp")
        .join(format!("phin-cli-test-{}-{nanos}-{id}", std::process::id()))
        .join("private")
        .join("phin.sock")
}

fn wait_for_lines(path: &Path, count: usize) -> String {
    let deadline = Instant::now() + Duration::from_secs(2);
    loop {
        let text = std::fs::read_to_string(path).unwrap_or_default();
        if text.lines().count() >= count {
            return text;
        }
        assert!(
            Instant::now() < deadline,
            "timed out waiting for {count} lines in {path:?}"
        );
        thread::sleep(Duration::from_millis(20));
    }
}

fn phin_command(socket_path: &std::path::Path) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_phin"));
    command.env("PHIN_SOCKET_PATH", socket_path);
    command
}

#[test]
fn status_json_prints_the_current_report() {
    let socket_path = temp_socket_path();
    let engine = Arc::new(Mutex::new(PhinEngine::new()));
    let server = phin_ipc::PhinSocketServer::start(&socket_path, Arc::clone(&engine)).unwrap();

    let output = phin_command(&socket_path)
        .args(["status", "--json"])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(0));
    let stdout = String::from_utf8(output.stdout).unwrap();
    let report: serde_json::Value = serde_json::from_str(stdout.trim_end()).unwrap();
    assert_eq!(report["awake"], false);
    assert_eq!(report["sessions"], serde_json::json!([]));
    assert!(stdout.ends_with('\n'));
    assert_eq!(stdout.lines().count(), 1);

    let cleanup_root = socket_path
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf();
    drop(server);
    std::fs::remove_dir_all(cleanup_root).unwrap();
}

#[test]
fn human_status_prints_the_same_idle_state_as_the_menu() {
    let socket_path = temp_socket_path();
    let engine = Arc::new(Mutex::new(PhinEngine::new()));
    let server = phin_ipc::PhinSocketServer::start(&socket_path, Arc::clone(&engine)).unwrap();

    let output = phin_command(&socket_path).arg("status").output().unwrap();

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "Phin is off\nKeep the lid open\n"
    );

    let cleanup_root = socket_path
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf();
    drop(server);
    std::fs::remove_dir_all(cleanup_root).unwrap();
}

#[test]
fn status_watch_prints_the_initial_json_report_and_each_change() {
    let socket_path = temp_socket_path();
    let engine = Arc::new(Mutex::new(PhinEngine::new()));
    let server = phin_ipc::PhinSocketServer::start(&socket_path, Arc::clone(&engine)).unwrap();
    let output_path = socket_path
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("watch.out");
    let output_file = File::create(&output_path).unwrap();
    let mut child = phin_command(&socket_path)
        .args(["status", "--json", "--watch"])
        .stdout(Stdio::from(output_file))
        .spawn()
        .unwrap();

    wait_for_lines(&output_path, 1);
    {
        let mut engine = engine.lock().unwrap();
        let effects = engine.start_user_session(Some(3_600), at(1_000, 1_796_516_640_000));
        let phin_core::EngineEffect::CreateIdleSleepAssertion { effect_id, .. } = effects[0] else {
            panic!("expected an assertion creation effect");
        };
        engine.idle_assertion_applied(effect_id, 42, at(1_500, 1_796_516_640_500));
    }
    wait_for_lines(&output_path, 2);
    engine
        .lock()
        .unwrap()
        .stop_all_sessions(at(2_000, 1_796_516_641_000));
    let stdout = wait_for_lines(&output_path, 3);
    child.kill().unwrap();
    child.wait().unwrap();

    let reports = stdout
        .lines()
        .map(|line| serde_json::from_str::<serde_json::Value>(line).unwrap())
        .collect::<Vec<_>>();
    assert_eq!(reports.len(), 3, "unexpected output: {stdout}");
    assert_eq!(reports[0]["awake"], false);
    assert_eq!(reports[1]["awake"], true);
    assert_eq!(reports[2]["awake"], false);
    assert_eq!(reports[2]["sessions"], serde_json::json!([]));

    let cleanup_root = socket_path
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf();
    drop(server);
    std::fs::remove_dir_all(cleanup_root).unwrap();
}

#[test]
fn status_exits_five_when_the_socket_is_unavailable() {
    let socket_path = PathBuf::from("/tmp/phin-definitely-not-running.sock");
    let _ = std::fs::remove_file(&socket_path);

    let output = phin_command(&socket_path)
        .args(["status", "--json"])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(5));
    assert!(
        String::from_utf8(output.stderr)
            .unwrap()
            .contains("unavailable")
    );
}

#[test]
fn version_prints_the_embedded_cli_version() {
    let output = Command::new(env!("CARGO_BIN_EXE_phin"))
        .arg("version")
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(String::from_utf8(output.stdout).unwrap(), "phin 0.1.0\n");
}

#[test]
fn status_watch_prints_the_grace_and_final_idle_transitions() {
    let socket_path = temp_socket_path();
    let engine = Arc::new(Mutex::new(PhinEngine::new()));
    let server = phin_ipc::PhinSocketServer::start(&socket_path, Arc::clone(&engine)).unwrap();
    let output_path = socket_path
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("watch-grace.out");
    let output_file = File::create(&output_path).unwrap();
    let mut child = phin_command(&socket_path)
        .args(["status", "--json", "--watch"])
        .stdout(Stdio::from(output_file))
        .spawn()
        .unwrap();

    wait_for_lines(&output_path, 1);
    {
        let mut engine = engine.lock().unwrap();
        let effects = engine.start_user_session(Some(1), at(1_000, 1_796_516_640_000));
        let phin_core::EngineEffect::CreateIdleSleepAssertion { effect_id, .. } = effects[0] else {
            panic!("expected an assertion creation effect");
        };
        engine.idle_assertion_applied(effect_id, 42, at(1_100, 1_796_516_640_100));
    }
    wait_for_lines(&output_path, 2);
    engine.lock().unwrap().tick(at(2_000, 1_796_516_641_000));
    wait_for_lines(&output_path, 3);
    engine.lock().unwrap().tick(at(182_000, 1_796_516_821_000));
    let stdout = wait_for_lines(&output_path, 4);
    child.kill().unwrap();
    child.wait().unwrap();

    let reports = stdout
        .lines()
        .map(|line| serde_json::from_str::<serde_json::Value>(line).unwrap())
        .collect::<Vec<_>>();
    assert_eq!(reports.len(), 4, "unexpected output: {stdout}");
    assert_eq!(reports[1]["awake"], true);
    assert_eq!(reports[1]["sessions"].as_array().unwrap().len(), 1);
    assert_eq!(reports[2]["awake"], true);
    assert_eq!(reports[2]["sessions"].as_array().unwrap().len(), 0);
    assert!(reports[2]["grace_ends_at"].is_string());
    assert_eq!(reports[3]["awake"], false);
    assert!(reports[3].get("grace_ends_at").is_none());

    let cleanup_root = socket_path
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf();
    drop(server);
    std::fs::remove_dir_all(cleanup_root).unwrap();
}
