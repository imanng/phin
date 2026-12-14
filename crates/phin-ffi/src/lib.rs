use std::error::Error;
use std::fmt::{Display, Formatter};
use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard};

uniffi::setup_scaffolding!();

#[uniffi::export]
pub fn phin_version() -> String {
    phin_core::version().to_owned()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum SessionLifecycleState {
    Idle,
    Starting,
    Active,
}

impl From<phin_core::SessionLifecycleState> for SessionLifecycleState {
    fn from(value: phin_core::SessionLifecycleState) -> Self {
        match value {
            phin_core::SessionLifecycleState::Idle => Self::Idle,
            phin_core::SessionLifecycleState::Starting => Self::Starting,
            phin_core::SessionLifecycleState::Active => Self::Active,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum LidGuidance {
    KeepOpenNotSetUp,
}

impl From<phin_core::LidGuidance> for LidGuidance {
    fn from(value: phin_core::LidGuidance) -> Self {
        match value {
            phin_core::LidGuidance::KeepOpenNotSetUp => Self::KeepOpenNotSetUp,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum EngineEffect {
    CreateIdleSleepAssertion {
        effect_id: u64,
        assertion_name: String,
    },
    ReleaseIdleSleepAssertion {
        effect_id: u64,
        assertion_id: u32,
    },
}

impl From<phin_core::EngineEffect> for EngineEffect {
    fn from(value: phin_core::EngineEffect) -> Self {
        match value {
            phin_core::EngineEffect::CreateIdleSleepAssertion {
                effect_id,
                assertion_name,
            } => Self::CreateIdleSleepAssertion {
                effect_id,
                assertion_name,
            },
            phin_core::EngineEffect::ReleaseIdleSleepAssertion {
                effect_id,
                assertion_id,
            } => Self::ReleaseIdleSleepAssertion {
                effect_id,
                assertion_id,
            },
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct UserSessionSnapshot {
    pub session_id: String,
    pub started_at_continuous_ms: u64,
    pub ends_at_continuous_ms: u64,
    pub ends_at_unix_ms: u64,
}

impl From<phin_core::UserSessionSnapshot> for UserSessionSnapshot {
    fn from(value: phin_core::UserSessionSnapshot) -> Self {
        Self {
            session_id: value.session_id,
            started_at_continuous_ms: value.started_at_continuous_ms,
            ends_at_continuous_ms: value.ends_at_continuous_ms,
            ends_at_unix_ms: value.ends_at_unix_ms,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct EngineSnapshot {
    pub lifecycle: SessionLifecycleState,
    pub user_session: Option<UserSessionSnapshot>,
    pub lid_guidance: LidGuidance,
    pub last_error: Option<String>,
}

impl From<phin_core::EngineSnapshot> for EngineSnapshot {
    fn from(value: phin_core::EngineSnapshot) -> Self {
        Self {
            lifecycle: value.lifecycle.into(),
            user_session: value.user_session.map(Into::into),
            lid_guidance: value.lid_guidance.into(),
            last_error: value.last_error,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Error)]
#[uniffi(flat_error)]
pub enum PhinBridgeError {
    Socket(String),
}

impl Display for PhinBridgeError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Socket(message) => formatter.write_str(message),
        }
    }
}

impl Error for PhinBridgeError {}

#[derive(Debug, uniffi::Object)]
pub struct PhinEngineBridge {
    engine: Arc<Mutex<phin_core::PhinEngine>>,
    socket_server: Mutex<Option<phin_ipc::PhinSocketServer>>,
}

#[uniffi::export]
impl PhinEngineBridge {
    #[uniffi::constructor]
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            engine: Arc::new(Mutex::new(phin_core::PhinEngine::new())),
            socket_server: Mutex::new(None),
        })
    }

    pub fn start_user_session(
        &self,
        duration_seconds: u64,
        now: u64,
        unix_now_ms: u64,
    ) -> Vec<EngineEffect> {
        self.engine()
            .start_user_session(duration_seconds, now, unix_now_ms)
            .into_iter()
            .map(Into::into)
            .collect()
    }

    pub fn stop_all_sessions(&self, now: u64) -> Vec<EngineEffect> {
        self.engine()
            .stop_all_sessions(now)
            .into_iter()
            .map(Into::into)
            .collect()
    }

    pub fn tick(&self, now: u64) -> Vec<EngineEffect> {
        self.engine()
            .tick(now)
            .into_iter()
            .map(Into::into)
            .collect()
    }

    pub fn idle_assertion_applied(
        &self,
        effect_id: u64,
        assertion_id: u32,
        now: u64,
    ) -> Vec<EngineEffect> {
        self.engine()
            .idle_assertion_applied(effect_id, assertion_id, now)
            .into_iter()
            .map(Into::into)
            .collect()
    }

    pub fn idle_assertion_failed(
        &self,
        effect_id: u64,
        message: String,
        now: u64,
    ) -> Vec<EngineEffect> {
        self.engine()
            .idle_assertion_failed(effect_id, message, now)
            .into_iter()
            .map(Into::into)
            .collect()
    }

    pub fn snapshot(&self) -> EngineSnapshot {
        self.engine().snapshot().into()
    }

    pub fn start_socket_server(&self) -> Result<(), PhinBridgeError> {
        let path = phin_ipc::default_socket_path();
        self.start_socket_server_at(path.to_string_lossy().into_owned())
    }

    pub fn stop_socket_server(&self) {
        self.socket_server
            .lock()
            .expect("phin socket server mutex poisoned")
            .take();
    }
}

impl PhinEngineBridge {
    pub fn start_socket_server_at(&self, path: String) -> Result<(), PhinBridgeError> {
        let mut socket_server = self
            .socket_server
            .lock()
            .expect("phin socket server mutex poisoned");
        if socket_server.is_some() {
            return Err(PhinBridgeError::Socket(
                "the Phin socket server is already running".to_string(),
            ));
        }
        let server = phin_ipc::PhinSocketServer::start(Path::new(&path), Arc::clone(&self.engine))
            .map_err(|error| PhinBridgeError::Socket(error.to_string()))?;
        *socket_server = Some(server);
        Ok(())
    }

    fn engine(&self) -> MutexGuard<'_, phin_core::PhinEngine> {
        self.engine.lock().expect("phin engine mutex poisoned")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exposes_the_core_version() {
        assert_eq!(phin_version(), phin_core::version());
    }

    #[test]
    fn bridge_socket_server_serves_the_same_engine_instance() {
        let engine = PhinEngineBridge::new();
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let socket_path = std::path::PathBuf::from("/tmp")
            .join(format!("phin-ffi-test-{}-{nanos}", std::process::id()))
            .join("private")
            .join("phin.sock");
        let socket_path_text = socket_path.to_string_lossy().into_owned();

        engine
            .start_socket_server_at(socket_path_text.clone())
            .unwrap();
        let effects = engine.start_user_session(3_600, 1_000, 1_796_516_640_000);
        let EngineEffect::CreateIdleSleepAssertion { effect_id, .. } = effects[0] else {
            panic!("expected an assertion creation effect");
        };
        engine.idle_assertion_applied(effect_id, 42, 1_500);

        let report = phin_ipc::request_status(&socket_path).unwrap();

        assert!(report.awake);
        assert_eq!(report.sessions[0].session_id, "user-1");
        engine.stop_socket_server();
        let cleanup_root = socket_path
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .to_path_buf();
        let _ = std::fs::remove_dir_all(cleanup_root);
    }

    #[test]
    fn bridge_exposes_engine_commands_and_snapshots() {
        let engine = PhinEngineBridge::new();

        let effects = engine.start_user_session(3_600, 1_000, 1_796_516_640_000);

        assert!(matches!(
            effects.first(),
            Some(EngineEffect::CreateIdleSleepAssertion { .. })
        ));
        let snapshot = engine.snapshot();
        assert_eq!(snapshot.lifecycle, SessionLifecycleState::Starting);
        let session = snapshot.user_session.expect("expected a user session");
        assert_eq!(session.session_id, "user-1");
        assert_eq!(session.ends_at_unix_ms, 1_796_520_240_000);
    }
}
