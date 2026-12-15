use std::error::Error;
use std::fmt::{Display, Formatter};
use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard};

uniffi::setup_scaffolding!();

#[uniffi::export]
pub fn phin_version() -> String {
    phin_core::version().to_owned()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Record)]
pub struct EngineTime {
    pub continuous_ms: u64,
    pub unix_ms: u64,
}

impl From<EngineTime> for phin_core::EngineTime {
    fn from(value: EngineTime) -> Self {
        Self {
            continuous_ms: value.continuous_ms,
            unix_ms: value.unix_ms,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum SessionLifecycleState {
    Idle,
    Starting,
    Active,
    Warning,
    Grace,
}

impl From<phin_core::SessionLifecycleState> for SessionLifecycleState {
    fn from(value: phin_core::SessionLifecycleState) -> Self {
        match value {
            phin_core::SessionLifecycleState::Idle => Self::Idle,
            phin_core::SessionLifecycleState::Starting => Self::Starting,
            phin_core::SessionLifecycleState::Active => Self::Active,
            phin_core::SessionLifecycleState::Warning => Self::Warning,
            phin_core::SessionLifecycleState::Grace => Self::Grace,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum SessionState {
    Starting,
    Active,
    Warning,
}

impl From<phin_core::SessionState> for SessionState {
    fn from(value: phin_core::SessionState) -> Self {
        match value {
            phin_core::SessionState::Starting => Self::Starting,
            phin_core::SessionState::Active => Self::Active,
            phin_core::SessionState::Warning => Self::Warning,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum SessionOwner {
    User,
}

impl From<phin_core::SessionOwner> for SessionOwner {
    fn from(value: phin_core::SessionOwner) -> Self {
        match value {
            phin_core::SessionOwner::User => Self::User,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum PowerSource {
    Unknown,
    PowerAdapter,
    Battery,
}

impl From<PowerSource> for phin_core::PowerSource {
    fn from(value: PowerSource) -> Self {
        match value {
            PowerSource::Unknown => Self::Unknown,
            PowerSource::PowerAdapter => Self::PowerAdapter,
            PowerSource::Battery => Self::Battery,
        }
    }
}

impl From<phin_core::PowerSource> for PowerSource {
    fn from(value: phin_core::PowerSource) -> Self {
        match value {
            phin_core::PowerSource::Unknown => Self::Unknown,
            phin_core::PowerSource::PowerAdapter => Self::PowerAdapter,
            phin_core::PowerSource::Battery => Self::Battery,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum ThermalState {
    Nominal,
    Fair,
    Serious,
    Critical,
}

impl From<ThermalState> for phin_core::ThermalState {
    fn from(value: ThermalState) -> Self {
        match value {
            ThermalState::Nominal => Self::Nominal,
            ThermalState::Fair => Self::Fair,
            ThermalState::Serious => Self::Serious,
            ThermalState::Critical => Self::Critical,
        }
    }
}

impl From<phin_core::ThermalState> for ThermalState {
    fn from(value: phin_core::ThermalState) -> Self {
        match value {
            phin_core::ThermalState::Nominal => Self::Nominal,
            phin_core::ThermalState::Fair => Self::Fair,
            phin_core::ThermalState::Serious => Self::Serious,
            phin_core::ThermalState::Critical => Self::Critical,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum EndAction {
    SleepAsUsual,
    LockScreen,
    SleepNow,
}

impl From<EndAction> for phin_core::EndAction {
    fn from(value: EndAction) -> Self {
        match value {
            EndAction::SleepAsUsual => Self::SleepAsUsual,
            EndAction::LockScreen => Self::LockScreen,
            EndAction::SleepNow => Self::SleepNow,
        }
    }
}

impl From<phin_core::EndAction> for EndAction {
    fn from(value: phin_core::EndAction) -> Self {
        match value {
            phin_core::EndAction::SleepAsUsual => Self::SleepAsUsual,
            phin_core::EndAction::LockScreen => Self::LockScreen,
            phin_core::EndAction::SleepNow => Self::SleepNow,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum StopReason {
    Timer,
    UserStop,
    MaxTime,
    BatteryFloor,
    Heat,
    BatteryTemp,
}

impl From<phin_core::StopReason> for StopReason {
    fn from(value: phin_core::StopReason) -> Self {
        match value {
            phin_core::StopReason::Timer => Self::Timer,
            phin_core::StopReason::UserStop => Self::UserStop,
            phin_core::StopReason::MaxTime => Self::MaxTime,
            phin_core::StopReason::BatteryFloor => Self::BatteryFloor,
            phin_core::StopReason::Heat => Self::Heat,
            phin_core::StopReason::BatteryTemp => Self::BatteryTemp,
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
    CreateDisplaySleepAssertion {
        effect_id: u64,
        assertion_name: String,
    },
    ReleaseDisplaySleepAssertion {
        effect_id: u64,
        assertion_id: u32,
    },
    LockScreen,
    SleepNow,
    NotifySafetyStopComing {
        reason: StopReason,
        in_seconds: u64,
    },
    NotifySafetyStopped {
        reason: StopReason,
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
            phin_core::EngineEffect::CreateDisplaySleepAssertion {
                effect_id,
                assertion_name,
            } => Self::CreateDisplaySleepAssertion {
                effect_id,
                assertion_name,
            },
            phin_core::EngineEffect::ReleaseDisplaySleepAssertion {
                effect_id,
                assertion_id,
            } => Self::ReleaseDisplaySleepAssertion {
                effect_id,
                assertion_id,
            },
            phin_core::EngineEffect::LockScreen => Self::LockScreen,
            phin_core::EngineEffect::SleepNow => Self::SleepNow,
            phin_core::EngineEffect::NotifySafetyStopComing { reason, in_seconds } => {
                Self::NotifySafetyStopComing {
                    reason: reason.into(),
                    in_seconds,
                }
            }
            phin_core::EngineEffect::NotifySafetyStopped { reason } => Self::NotifySafetyStopped {
                reason: reason.into(),
            },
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

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct SessionSnapshot {
    pub session_id: String,
    pub owner: SessionOwner,
    pub state: SessionState,
    pub started_at_continuous_ms: u64,
    pub started_at_unix_ms: u64,
    pub ends_at_continuous_ms: Option<u64>,
    pub ends_at_unix_ms: Option<u64>,
    pub keeps_display_on: bool,
}

impl From<phin_core::SessionSnapshot> for SessionSnapshot {
    fn from(value: phin_core::SessionSnapshot) -> Self {
        Self {
            session_id: value.session_id,
            owner: value.owner.into(),
            state: value.state.into(),
            started_at_continuous_ms: value.started_at_continuous_ms,
            started_at_unix_ms: value.started_at_unix_ms,
            ends_at_continuous_ms: value.ends_at_continuous_ms,
            ends_at_unix_ms: value.ends_at_unix_ms,
            keeps_display_on: value.keeps_display_on,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct StoppingSnapshot {
    pub in_seconds: u64,
    pub reason: StopReason,
    pub detail: String,
}

impl From<phin_core::StoppingSnapshot> for StoppingSnapshot {
    fn from(value: phin_core::StoppingSnapshot) -> Self {
        Self {
            in_seconds: value.in_seconds,
            reason: value.reason.into(),
            detail: value.detail,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct LastStopSnapshot {
    pub at_unix_ms: u64,
    pub reason: StopReason,
    pub detail: String,
}

impl From<phin_core::LastStopSnapshot> for LastStopSnapshot {
    fn from(value: phin_core::LastStopSnapshot) -> Self {
        Self {
            at_unix_ms: value.at_unix_ms,
            reason: value.reason.into(),
            detail: value.detail,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct StartBlockerSnapshot {
    pub reason: StopReason,
    pub detail: String,
}

impl From<phin_core::StartBlockerSnapshot> for StartBlockerSnapshot {
    fn from(value: phin_core::StartBlockerSnapshot) -> Self {
        Self {
            reason: value.reason.into(),
            detail: value.detail,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct EngineSnapshot {
    pub lifecycle: SessionLifecycleState,
    pub sessions: Vec<SessionSnapshot>,
    pub lid_guidance: LidGuidance,
    pub lid_closed: Option<bool>,
    pub power_source: PowerSource,
    pub battery_percent: Option<u8>,
    pub thermal_state: Option<ThermalState>,
    pub battery_temperature_hundredths_celsius: Option<i32>,
    pub low_power_mode: Option<bool>,
    pub end_action: EndAction,
    pub keep_screen_on: bool,
    pub awake_period_started_at_continuous_ms: Option<u64>,
    pub cap_ends_at_continuous_ms: Option<u64>,
    pub cap_ends_at_unix_ms: Option<u64>,
    pub grace_ends_at_continuous_ms: Option<u64>,
    pub grace_ends_at_unix_ms: Option<u64>,
    pub stopping: Option<StoppingSnapshot>,
    pub last_stop: Option<LastStopSnapshot>,
    pub start_blocker: Option<StartBlockerSnapshot>,
    pub last_error: Option<String>,
}

impl From<phin_core::EngineSnapshot> for EngineSnapshot {
    fn from(value: phin_core::EngineSnapshot) -> Self {
        Self {
            lifecycle: value.lifecycle.into(),
            sessions: value.sessions.into_iter().map(Into::into).collect(),
            lid_guidance: value.lid_guidance.into(),
            lid_closed: value.lid_closed,
            power_source: value.power_source.into(),
            battery_percent: value.battery_percent,
            thermal_state: value.thermal_state.map(Into::into),
            battery_temperature_hundredths_celsius: value.battery_temperature_hundredths_celsius,
            low_power_mode: value.low_power_mode,
            end_action: value.end_action.into(),
            keep_screen_on: value.keep_screen_on,
            awake_period_started_at_continuous_ms: value.awake_period_started_at_continuous_ms,
            cap_ends_at_continuous_ms: value.cap_ends_at_continuous_ms,
            cap_ends_at_unix_ms: value.cap_ends_at_unix_ms,
            grace_ends_at_continuous_ms: value.grace_ends_at_continuous_ms,
            grace_ends_at_unix_ms: value.grace_ends_at_unix_ms,
            stopping: value.stopping.map(Into::into),
            last_stop: value.last_stop.map(Into::into),
            start_blocker: value.start_blocker.map(Into::into),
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
        duration_seconds: Option<u64>,
        at: EngineTime,
    ) -> Vec<EngineEffect> {
        self.engine()
            .start_user_session(duration_seconds, at.into())
            .into_iter()
            .map(Into::into)
            .collect()
    }

    pub fn start_user_session_until(
        &self,
        target_unix_ms: u64,
        at: EngineTime,
    ) -> Vec<EngineEffect> {
        self.engine()
            .start_user_session_until(target_unix_ms, at.into())
            .into_iter()
            .map(Into::into)
            .collect()
    }

    pub fn extend_user_session(&self, seconds: u64, at: EngineTime) -> Vec<EngineEffect> {
        self.engine()
            .extend_user_session(seconds, at.into())
            .into_iter()
            .map(Into::into)
            .collect()
    }

    pub fn refresh_user_session(&self, duration_seconds: u64, at: EngineTime) -> Vec<EngineEffect> {
        self.engine()
            .refresh_user_session(duration_seconds, at.into())
            .into_iter()
            .map(Into::into)
            .collect()
    }

    pub fn stop_all_sessions(&self, at: EngineTime) -> Vec<EngineEffect> {
        self.engine()
            .stop_all_sessions(at.into())
            .into_iter()
            .map(Into::into)
            .collect()
    }

    pub fn tick(&self, at: EngineTime) -> Vec<EngineEffect> {
        self.engine()
            .tick(at.into())
            .into_iter()
            .map(Into::into)
            .collect()
    }

    pub fn idle_assertion_applied(
        &self,
        effect_id: u64,
        assertion_id: u32,
        at: EngineTime,
    ) -> Vec<EngineEffect> {
        self.engine()
            .idle_assertion_applied(effect_id, assertion_id, at.into())
            .into_iter()
            .map(Into::into)
            .collect()
    }

    pub fn idle_assertion_failed(
        &self,
        effect_id: u64,
        message: String,
        at: EngineTime,
    ) -> Vec<EngineEffect> {
        self.engine()
            .idle_assertion_failed(effect_id, message, at.into())
            .into_iter()
            .map(Into::into)
            .collect()
    }

    pub fn display_assertion_applied(
        &self,
        effect_id: u64,
        assertion_id: u32,
        at: EngineTime,
    ) -> Vec<EngineEffect> {
        self.engine()
            .display_assertion_applied(effect_id, assertion_id, at.into())
            .into_iter()
            .map(Into::into)
            .collect()
    }

    pub fn display_assertion_failed(
        &self,
        effect_id: u64,
        message: String,
        at: EngineTime,
    ) -> Vec<EngineEffect> {
        self.engine()
            .display_assertion_failed(effect_id, message, at.into())
            .into_iter()
            .map(Into::into)
            .collect()
    }

    pub fn power_source_changed(&self, source: PowerSource, at: EngineTime) -> Vec<EngineEffect> {
        self.engine()
            .power_source_changed(source.into(), at.into())
            .into_iter()
            .map(Into::into)
            .collect()
    }

    pub fn power_facts_changed(
        &self,
        source: PowerSource,
        battery_percent: Option<u8>,
        at: EngineTime,
    ) -> Vec<EngineEffect> {
        self.engine()
            .power_facts_changed(source.into(), battery_percent, at.into())
            .into_iter()
            .map(Into::into)
            .collect()
    }

    pub fn thermal_state_changed(&self, state: ThermalState, at: EngineTime) -> Vec<EngineEffect> {
        self.engine()
            .thermal_state_changed(state.into(), at.into())
            .into_iter()
            .map(Into::into)
            .collect()
    }

    pub fn battery_temperature_changed(
        &self,
        hundredths_celsius: Option<i32>,
        at: EngineTime,
    ) -> Vec<EngineEffect> {
        self.engine()
            .battery_temperature_changed(hundredths_celsius, at.into())
            .into_iter()
            .map(Into::into)
            .collect()
    }

    pub fn low_power_mode_changed(&self, enabled: bool, at: EngineTime) -> Vec<EngineEffect> {
        self.engine()
            .low_power_mode_changed(enabled, at.into())
            .into_iter()
            .map(Into::into)
            .collect()
    }

    pub fn set_lid_open_battery_floor_percent(
        &self,
        percent: u8,
        at: EngineTime,
    ) -> Vec<EngineEffect> {
        self.engine()
            .set_lid_open_battery_floor_percent(percent, at.into())
            .into_iter()
            .map(Into::into)
            .collect()
    }

    pub fn set_lid_open_heat_limit(
        &self,
        limit: ThermalState,
        at: EngineTime,
    ) -> Vec<EngineEffect> {
        self.engine()
            .set_lid_open_heat_limit(limit.into(), at.into())
            .into_iter()
            .map(Into::into)
            .collect()
    }

    pub fn set_battery_temperature_limit_hundredths_celsius(
        &self,
        hundredths_celsius: i32,
        at: EngineTime,
    ) -> Vec<EngineEffect> {
        self.engine()
            .set_battery_temperature_limit_hundredths_celsius(hundredths_celsius, at.into())
            .into_iter()
            .map(Into::into)
            .collect()
    }

    pub fn lid_state_changed(&self, closed: bool, at: EngineTime) -> Vec<EngineEffect> {
        self.engine()
            .lid_state_changed(closed, at.into())
            .into_iter()
            .map(Into::into)
            .collect()
    }

    pub fn set_end_action(&self, action: EndAction) {
        self.engine().set_end_action(action.into());
    }

    pub fn set_general_cap(&self, seconds: Option<u64>, at: EngineTime) -> Vec<EngineEffect> {
        self.engine()
            .set_general_cap(seconds, at.into())
            .into_iter()
            .map(Into::into)
            .collect()
    }

    pub fn set_keep_screen_on(&self, enabled: bool, at: EngineTime) -> Vec<EngineEffect> {
        self.engine()
            .set_keep_screen_on(enabled, at.into())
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

    fn at(continuous_ms: u64, unix_ms: u64) -> EngineTime {
        EngineTime {
            continuous_ms,
            unix_ms,
        }
    }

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
        let effects = engine.start_user_session(Some(3_600), at(1_000, 1_796_516_640_000));
        let EngineEffect::CreateIdleSleepAssertion { effect_id, .. } = effects[0] else {
            panic!("expected an assertion creation effect");
        };
        engine.idle_assertion_applied(effect_id, 42, at(1_500, 1_796_516_640_500));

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

        let effects = engine.start_user_session(Some(3_600), at(1_000, 1_796_516_640_000));

        assert!(matches!(
            effects.first(),
            Some(EngineEffect::CreateIdleSleepAssertion { .. })
        ));
        let snapshot = engine.snapshot();
        assert_eq!(snapshot.lifecycle, SessionLifecycleState::Starting);
        let session = snapshot.sessions.first().expect("expected a user session");
        assert_eq!(session.session_id, "user-1");
        assert_eq!(session.ends_at_unix_ms, Some(1_796_520_240_000));
    }
}
