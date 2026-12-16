use std::fs::{self, File};
use std::io::{self, Write};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use phin_core::{EngineSettings, LogEntry, PersistentEngineState};
use serde::{Deserialize, Serialize};

const SETTINGS_VERSION: u32 = 1;
const SESSIONS_VERSION: u32 = 1;
const HISTORY_MAX_AGE_MS: u64 = 7 * 24 * 60 * 60 * 1_000;
const HISTORY_MAX_BYTES: usize = 1_024 * 1_024;

pub fn default_store_directory() -> PathBuf {
    if let Some(path) = std::env::var_os("PHIN_STATE_DIRECTORY") {
        return PathBuf::from(path);
    }
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/"));
    home.join("Library")
        .join("Application Support")
        .join("Phin")
}

#[cfg(target_os = "macos")]
pub fn boot_session_uuid() -> io::Result<String> {
    use std::ffi::CString;
    use std::os::raw::c_void;

    let name = CString::new("kern.bootsessionuuid").expect("sysctl name contains no NUL");
    let mut length = 0usize;
    let result = unsafe {
        libc::sysctlbyname(
            name.as_ptr(),
            std::ptr::null_mut(),
            &mut length,
            std::ptr::null_mut(),
            0,
        )
    };
    if result != 0 || length == 0 {
        return Err(io::Error::last_os_error());
    }
    let mut bytes = vec![0u8; length];
    let result = unsafe {
        libc::sysctlbyname(
            name.as_ptr(),
            bytes.as_mut_ptr().cast::<c_void>(),
            &mut length,
            std::ptr::null_mut(),
            0,
        )
    };
    if result != 0 {
        return Err(io::Error::last_os_error());
    }
    while bytes.last() == Some(&0) {
        bytes.pop();
    }
    String::from_utf8(bytes).map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))
}

#[cfg(all(not(target_os = "macos"), target_os = "linux"))]
pub fn boot_session_uuid() -> io::Result<String> {
    Ok(fs::read_to_string("/proc/sys/kernel/random/boot_id")?
        .trim()
        .to_string())
}

#[cfg(not(any(target_os = "macos", target_os = "linux")))]
pub fn boot_session_uuid() -> io::Result<String> {
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "boot session identity is unsupported on this platform",
    ))
}

#[derive(Debug)]
pub struct PhinStore {
    root: PathBuf,
    saved_settings_json: Option<String>,
    saved_sessions_json: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct SettingsFile {
    version: u32,
    #[serde(flatten)]
    settings: EngineSettings,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct SessionsFile {
    version: u32,
    boot_session_uuid: String,
    state: PersistentEngineState,
}

impl PhinStore {
    pub fn open(root: &Path) -> io::Result<Self> {
        fs::create_dir_all(root)?;
        fs::set_permissions(root, fs::Permissions::from_mode(0o700))?;
        Ok(Self {
            root: root.to_path_buf(),
            saved_settings_json: None,
            saved_sessions_json: None,
        })
    }

    pub fn load_settings(&self) -> io::Result<EngineSettings> {
        let path = self.settings_path();
        let bytes = match fs::read(&path) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                return Ok(EngineSettings::default());
            }
            Err(error) => return Err(error),
        };
        let file = serde_json::from_slice::<SettingsFile>(&bytes)
            .ok()
            .filter(|file| file.version == SETTINGS_VERSION && settings_are_valid(&file.settings));
        Ok(file.map(|file| file.settings).unwrap_or_default())
    }

    pub fn save_settings(&mut self, settings: EngineSettings) -> io::Result<()> {
        let file = SettingsFile {
            version: SETTINGS_VERSION,
            settings,
        };
        let json = serde_json::to_string_pretty(&file)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        if self.saved_settings_json.as_deref() == Some(json.as_str()) {
            return Ok(());
        }
        atomic_write(&self.settings_path(), json.as_bytes())?;
        self.saved_settings_json = Some(json);
        Ok(())
    }

    pub fn load_sessions(&self) -> io::Result<Option<(String, PersistentEngineState)>> {
        let bytes = match fs::read(self.sessions_path()) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error),
        };
        let file = serde_json::from_slice::<SessionsFile>(&bytes)
            .ok()
            .filter(|file| file.version == SESSIONS_VERSION);
        Ok(file.map(|file| (file.boot_session_uuid, file.state)))
    }

    pub fn save_sessions(
        &mut self,
        boot_session_uuid: &str,
        state: &PersistentEngineState,
    ) -> io::Result<()> {
        let file = SessionsFile {
            version: SESSIONS_VERSION,
            boot_session_uuid: boot_session_uuid.to_string(),
            state: state.clone(),
        };
        let json = serde_json::to_string_pretty(&file)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        if self.saved_sessions_json.as_deref() == Some(json.as_str()) {
            return Ok(());
        }
        atomic_write(&self.sessions_path(), json.as_bytes())?;
        self.saved_sessions_json = Some(json);
        Ok(())
    }

    pub fn append_log(&self, entry: &LogEntry, now_unix_ms: u64) -> io::Result<()> {
        let path = self.history_path();
        let existing = match fs::read_to_string(&path) {
            Ok(contents) => contents,
            Err(error) if error.kind() == io::ErrorKind::NotFound => String::new(),
            Err(error) => return Err(error),
        };
        let oldest_kept_unix_ms = now_unix_ms.saturating_sub(HISTORY_MAX_AGE_MS);
        let mut lines: Vec<String> = existing
            .lines()
            .filter(|line| {
                serde_json::from_str::<serde_json::Value>(line)
                    .ok()
                    .and_then(|entry| entry.get("at_unix_ms")?.as_u64())
                    .is_some_and(|at_unix_ms| at_unix_ms >= oldest_kept_unix_ms)
            })
            .map(ToOwned::to_owned)
            .collect();
        let line = serde_json::to_string(entry)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        lines.push(line);
        while lines.iter().map(|line| line.len() + 1).sum::<usize>() > HISTORY_MAX_BYTES
            && !lines.is_empty()
        {
            lines.remove(0);
        }
        let mut contents = lines.join("\n");
        if !contents.is_empty() {
            contents.push('\n');
        }
        atomic_write(&path, contents.as_bytes())
    }

    fn settings_path(&self) -> PathBuf {
        self.root.join("settings.json")
    }

    fn sessions_path(&self) -> PathBuf {
        self.root.join("sessions.json")
    }

    fn history_path(&self) -> PathBuf {
        self.root.join("history.jsonl")
    }
}

fn settings_are_valid(settings: &EngineSettings) -> bool {
    let cap_is_valid = settings
        .general_cap_seconds
        .is_none_or(|seconds| (1..=86_400).contains(&seconds));
    cap_is_valid
        && (10..=50).contains(&settings.lid_open_battery_floor_percent)
        && settings.lid_open_heat_limit != phin_core::ThermalState::Nominal
        && (4_000..=5_000).contains(&settings.battery_temperature_limit_hundredths_celsius)
        && (20..=50).contains(&settings.lid_closed_battery_floor_percent)
        && matches!(
            settings.lid_closed_heat_limit,
            phin_core::ThermalState::Fair | phin_core::ThermalState::Serious
        )
        && matches!(
            settings.lid_closed_on_battery_cap_seconds,
            Some(3_600 | 7_200 | 14_400)
        )
}

fn atomic_write(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let file_name = path
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidInput, "store path has no file name")
        })?;
    let temporary = path.with_file_name(format!(
        ".{file_name}.tmp-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or(0)
    ));
    let write_result = (|| {
        let mut file = File::create(&temporary)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        drop(file);
        fs::set_permissions(&temporary, fs::Permissions::from_mode(0o600))?;
        fs::rename(&temporary, path)?;
        if let Some(parent) = path.parent() {
            File::open(parent)?.sync_all()?;
        }
        Ok(())
    })();
    if write_result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    write_result
}
