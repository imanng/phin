use std::fs;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use phin_core::PhinEngine;

use crate::{DispatcherResponse, StatusReport, dispatch_json_rpc_request, status_report};

const MAX_REQUEST_LINE_BYTES: usize = 64 * 1_024;
const SUBSCRIPTION_POLL_INTERVAL: Duration = Duration::from_millis(100);

#[derive(Debug)]
pub struct PhinSocketServer {
    path: PathBuf,
    shutdown: Arc<AtomicBool>,
    accept_thread: Option<JoinHandle<()>>,
}

impl PhinSocketServer {
    pub fn start(path: &Path, engine: Arc<Mutex<PhinEngine>>) -> io::Result<Self> {
        let directory = path.parent().ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                "socket path has no parent directory",
            )
        })?;
        ensure_private_directory(directory)?;
        remove_stale_socket(path)?;

        let listener = UnixListener::bind(path)?;
        if let Err(error) = fs::set_permissions(path, fs::Permissions::from_mode(0o600)) {
            let _ = fs::remove_file(path);
            return Err(error);
        }
        listener.set_nonblocking(true)?;

        let shutdown = Arc::new(AtomicBool::new(false));
        let accept_thread = thread::spawn({
            let shutdown = Arc::clone(&shutdown);
            move || accept_loop(listener, engine, shutdown)
        });

        Ok(Self {
            path: path.to_path_buf(),
            shutdown,
            accept_thread: Some(accept_thread),
        })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for PhinSocketServer {
    fn drop(&mut self) {
        self.shutdown.store(true, Ordering::SeqCst);
        if let Some(thread) = self.accept_thread.take() {
            let _ = thread.join();
        }
        let _ = fs::remove_file(&self.path);
    }
}

fn accept_loop(listener: UnixListener, engine: Arc<Mutex<PhinEngine>>, shutdown: Arc<AtomicBool>) {
    while !shutdown.load(Ordering::SeqCst) {
        match listener.accept() {
            Ok((stream, _)) => {
                if peer_belongs_to_server_user(&stream) {
                    let engine = Arc::clone(&engine);
                    let shutdown = Arc::clone(&shutdown);
                    thread::spawn(move || handle_connection(stream, engine, shutdown));
                }
            }
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                thread::sleep(Duration::from_millis(10));
            }
            Err(_) => thread::sleep(Duration::from_millis(10)),
        }
    }
}

fn handle_connection(
    stream: UnixStream,
    engine: Arc<Mutex<PhinEngine>>,
    shutdown: Arc<AtomicBool>,
) {
    let Ok(mut writer) = stream.try_clone() else {
        return;
    };
    let mut reader = BufReader::new(stream);

    while let Ok(Some(line)) = read_request_line(&mut reader) {
        let (response, report_at_dispatch) = {
            let engine = engine.lock().expect("phin engine mutex poisoned");
            let report = status_report(&engine);
            (dispatch_json_rpc_request(&line, &engine), report)
        };
        match response {
            DispatcherResponse::Single { json } => {
                if write_json_line(&mut writer, &json).is_err() {
                    return;
                }
            }
            DispatcherResponse::SubscriptionStarted { initial_json } => {
                if write_json_line(&mut writer, &initial_json).is_err() {
                    return;
                }
                run_subscription(writer, engine, report_at_dispatch, shutdown);
                return;
            }
        }
    }
}

fn run_subscription(
    mut writer: UnixStream,
    engine: Arc<Mutex<PhinEngine>>,
    initial_report: StatusReport,
    shutdown: Arc<AtomicBool>,
) {
    let mut last_report = initial_report;

    while !shutdown.load(Ordering::SeqCst) {
        thread::sleep(SUBSCRIPTION_POLL_INTERVAL);
        let report = {
            let engine = engine.lock().expect("phin engine mutex poisoned");
            status_report(&engine)
        };
        if report == last_report {
            continue;
        }
        let notification = subscription_notification(&report);
        if write_json_line(&mut writer, &notification).is_err() {
            return;
        }
        last_report = report;
    }
}

fn subscription_notification(report: &StatusReport) -> String {
    serde_json::json!({
        "jsonrpc": "2.0",
        "method": "status.changed",
        "params": report,
    })
    .to_string()
}

fn write_json_line(writer: &mut UnixStream, json: &str) -> io::Result<()> {
    writer.write_all(json.as_bytes())?;
    writer.write_all(b"\n")?;
    writer.flush()
}

fn read_request_line(reader: &mut BufReader<UnixStream>) -> io::Result<Option<String>> {
    let mut bytes = Vec::new();
    let length = reader
        .by_ref()
        .take((MAX_REQUEST_LINE_BYTES + 1) as u64)
        .read_until(b'\n', &mut bytes)?;
    if length == 0 {
        return Ok(None);
    }
    if length > MAX_REQUEST_LINE_BYTES || bytes.last() != Some(&b'\n') {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "JSON-RPC request line is too long or unterminated",
        ));
    }
    let line = String::from_utf8(bytes)
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "request is not UTF-8"))?;
    Ok(Some(line))
}

fn ensure_private_directory(directory: &Path) -> io::Result<()> {
    fs::create_dir_all(directory)?;
    let metadata = fs::metadata(directory)?;
    if !metadata.is_dir() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "socket parent is not a directory",
        ));
    }
    #[cfg(target_os = "macos")]
    {
        use std::os::unix::fs::MetadataExt;
        if metadata.uid() != unsafe { libc::geteuid() } {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "socket directory is owned by another user",
            ));
        }
    }
    fs::set_permissions(directory, fs::Permissions::from_mode(0o700))
}

fn remove_stale_socket(path: &Path) -> io::Result<()> {
    if !path.exists() {
        return Ok(());
    }
    match UnixStream::connect(path) {
        Ok(_) => Err(io::Error::new(
            io::ErrorKind::AddrInUse,
            "an active Phin socket already exists",
        )),
        Err(_) => fs::remove_file(path),
    }
}

#[cfg(target_os = "macos")]
fn peer_belongs_to_server_user(stream: &UnixStream) -> bool {
    use std::os::fd::AsRawFd;

    let mut peer_uid = 0;
    let mut peer_gid = 0;
    let result = unsafe { libc::getpeereid(stream.as_raw_fd(), &mut peer_uid, &mut peer_gid) };
    if result != 0 {
        return false;
    }

    let mut peer_pid: libc::pid_t = 0;
    let mut peer_pid_len = size_of::<libc::pid_t>() as libc::socklen_t;
    let _ = unsafe {
        libc::getsockopt(
            stream.as_raw_fd(),
            libc::SOL_LOCAL,
            libc::LOCAL_PEERPID,
            &mut peer_pid as *mut libc::pid_t as *mut libc::c_void,
            &mut peer_pid_len,
        )
    };

    peer_uid == unsafe { libc::geteuid() }
}

#[cfg(not(target_os = "macos"))]
fn peer_belongs_to_server_user(_stream: &UnixStream) -> bool {
    true
}
