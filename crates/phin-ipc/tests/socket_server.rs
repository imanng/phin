use std::io::{BufRead, BufReader, Write};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::UnixStream;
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
        .join(format!("phin-ipc-test-{}-{nanos}-{id}", std::process::id()))
        .join("private")
        .join("phin.sock")
}

#[test]
fn server_creates_a_private_socket_and_answers_status_get() {
    let socket_path = temp_socket_path();
    let engine = Arc::new(Mutex::new(PhinEngine::new()));

    let server = phin_ipc::PhinSocketServer::start(&socket_path, Arc::clone(&engine)).unwrap();

    let socket_mode = std::fs::metadata(&socket_path)
        .unwrap()
        .permissions()
        .mode()
        & 0o777;
    let directory_mode = std::fs::metadata(socket_path.parent().unwrap())
        .unwrap()
        .permissions()
        .mode()
        & 0o777;
    assert_eq!(socket_mode, 0o600);
    assert_eq!(directory_mode, 0o700);

    let mut stream = UnixStream::connect(&socket_path).unwrap();
    stream
        .write_all(br#"{"jsonrpc":"2.0","id":1,"method":"status.get","params":null}"#)
        .unwrap();
    stream.write_all(b"\n").unwrap();
    let mut line = String::new();
    BufReader::new(stream).read_line(&mut line).unwrap();
    let response: serde_json::Value = serde_json::from_str(&line).unwrap();
    assert_eq!(response["result"]["awake"], false);

    let cleanup_root = socket_path
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf();
    drop(server);
    assert!(!socket_path.exists());
    std::fs::remove_dir_all(cleanup_root).unwrap();
}

#[test]
fn status_subscribe_streams_a_notification_when_the_engine_changes() {
    let socket_path = temp_socket_path();
    let engine = Arc::new(Mutex::new(PhinEngine::new()));
    let server = phin_ipc::PhinSocketServer::start(&socket_path, Arc::clone(&engine)).unwrap();

    let mut stream = UnixStream::connect(&socket_path).unwrap();
    stream
        .set_read_timeout(Some(std::time::Duration::from_secs(2)))
        .unwrap();
    stream
        .write_all(br#"{"jsonrpc":"2.0","id":9,"method":"status.subscribe","params":null}"#)
        .unwrap();
    stream.write_all(b"\n").unwrap();
    let mut reader = BufReader::new(stream);
    let mut initial = String::new();
    reader.read_line(&mut initial).unwrap();
    let initial: serde_json::Value = serde_json::from_str(&initial).unwrap();
    assert_eq!(initial["result"]["awake"], false);

    {
        let mut engine = engine.lock().unwrap();
        let effects = engine.start_user_session(Some(3_600), at(1_000, 1_796_516_640_000));
        let phin_core::EngineEffect::CreateIdleSleepAssertion { effect_id, .. } = effects[0] else {
            panic!("expected an assertion creation effect");
        };
        engine.idle_assertion_applied(effect_id, 42, at(1_500, 1_796_516_640_500));
    }

    let mut notification = String::new();
    reader.read_line(&mut notification).unwrap();
    let notification: serde_json::Value = serde_json::from_str(&notification).unwrap();
    assert_eq!(notification["method"], "status.changed");
    assert_eq!(notification["params"]["awake"], true);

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
fn server_rejects_a_socket_directory_owned_by_another_user() {
    let socket_path = PathBuf::from("/tmp/phin-root-owned-parent-test.sock");

    let error =
        phin_ipc::PhinSocketServer::start(&socket_path, Arc::new(Mutex::new(PhinEngine::new())))
            .unwrap_err();

    assert_eq!(error.kind(), std::io::ErrorKind::PermissionDenied);
}
