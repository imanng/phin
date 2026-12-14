use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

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
        .join(format!(
            "phin-client-test-{}-{nanos}-{id}",
            std::process::id()
        ))
        .join("private")
        .join("phin.sock")
}

#[test]
fn request_status_returns_the_current_report() {
    let socket_path = temp_socket_path();
    let engine = Arc::new(Mutex::new(PhinEngine::new()));
    let server = phin_ipc::PhinSocketServer::start(&socket_path, Arc::clone(&engine)).unwrap();

    let report = phin_ipc::request_status(&socket_path).unwrap();

    assert!(!report.awake);
    assert!(report.sessions.is_empty());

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
fn status_subscriber_reads_the_initial_report_and_later_changes() {
    let socket_path = temp_socket_path();
    let engine = Arc::new(Mutex::new(PhinEngine::new()));
    let server = phin_ipc::PhinSocketServer::start(&socket_path, Arc::clone(&engine)).unwrap();
    let mut subscriber = phin_ipc::StatusSubscriber::connect(&socket_path).unwrap();

    assert!(!subscriber.next_report().unwrap().awake);

    {
        let mut engine = engine.lock().unwrap();
        let effects = engine.start_user_session(Some(3_600), at(1_000, 1_796_516_640_000));
        let phin_core::EngineEffect::CreateIdleSleepAssertion { effect_id, .. } = effects[0] else {
            panic!("expected an assertion creation effect");
        };
        engine.idle_assertion_applied(effect_id, 42, at(1_500, 1_796_516_640_500));
    }

    assert!(subscriber.next_report().unwrap().awake);

    let cleanup_root = socket_path
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf();
    drop(server);
    std::fs::remove_dir_all(cleanup_root).unwrap();
}
