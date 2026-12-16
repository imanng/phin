use std::error::Error;
use std::fmt::{Display, Formatter};
use std::path::{Path, PathBuf};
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
    Agent,
}

impl From<phin_core::SessionOwner> for SessionOwner {
    fn from(value: phin_core::SessionOwner) -> Self {
        match value {
            phin_core::SessionOwner::User => Self::User,
            phin_core::SessionOwner::Agent => Self::Agent,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Record)]
pub struct ProcessIdentity {
    pub pid: u32,
    pub start_identity: u64,
}

impl From<ProcessIdentity> for phin_core::ProcessIdentity {
    fn from(value: ProcessIdentity) -> Self {
        Self {
            pid: value.pid,
            start_identity: value.start_identity,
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
pub enum LidModeRequest {
    Inherit,
    LidOpen,
    LidClosed,
}

impl From<LidModeRequest> for phin_core::LidModeRequest {
    fn from(value: LidModeRequest) -> Self {
        match value {
            LidModeRequest::Inherit => Self::Inherit,
            LidModeRequest::LidOpen => Self::LidOpen,
            LidModeRequest::LidClosed => Self::LidClosed,
        }
    }
}

impl From<phin_core::LidModeRequest> for LidModeRequest {
    fn from(value: phin_core::LidModeRequest) -> Self {
        match value {
            phin_core::LidModeRequest::Inherit => Self::Inherit,
            phin_core::LidModeRequest::LidOpen => Self::LidOpen,
            phin_core::LidModeRequest::LidClosed => Self::LidClosed,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Record)]
pub struct LidEligibilityFacts {
    pub apple_silicon_macbook: bool,
    pub tested_macos_major: bool,
    pub self_test_passed: bool,
    pub helper_approved: bool,
    pub post_update_check_complete: bool,
    pub active_desktop_session: bool,
}

impl From<LidEligibilityFacts> for phin_core::LidEligibilityFacts {
    fn from(value: LidEligibilityFacts) -> Self {
        Self {
            apple_silicon_macbook: value.apple_silicon_macbook,
            tested_macos_major: value.tested_macos_major,
            self_test_passed: value.self_test_passed,
            helper_approved: value.helper_approved,
            post_update_check_complete: value.post_update_check_complete,
            active_desktop_session: value.active_desktop_session,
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
    PowerLost,
    LockFailed,
    MacSleep,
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
            phin_core::StopReason::PowerLost => Self::PowerLost,
            phin_core::StopReason::LockFailed => Self::LockFailed,
            phin_core::StopReason::MacSleep => Self::MacSleep,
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
    AcquireLidOverride {
        effect_id: u64,
    },
    ReleaseLidOverride {
        effect_id: u64,
    },
    SetBatteryLowPowerMode {
        effect_id: u64,
        enabled: bool,
    },
    LockScreen,
    LockScreenAndConfirm {
        effect_id: u64,
    },
    DisplayOff,
    SleepNow,
    NotifySafetyStopComing {
        reason: StopReason,
        in_seconds: u64,
    },
    NotifySafetyStopped {
        reason: StopReason,
    },
}

fn external_effect(value: phin_core::EngineEffect) -> Option<EngineEffect> {
    match value {
        phin_core::EngineEffect::CreateIdleSleepAssertion {
            effect_id,
            assertion_name,
        } => Some(EngineEffect::CreateIdleSleepAssertion {
            effect_id,
            assertion_name,
        }),
        phin_core::EngineEffect::ReleaseIdleSleepAssertion {
            effect_id,
            assertion_id,
        } => Some(EngineEffect::ReleaseIdleSleepAssertion {
            effect_id,
            assertion_id,
        }),
        phin_core::EngineEffect::CreateDisplaySleepAssertion {
            effect_id,
            assertion_name,
        } => Some(EngineEffect::CreateDisplaySleepAssertion {
            effect_id,
            assertion_name,
        }),
        phin_core::EngineEffect::ReleaseDisplaySleepAssertion {
            effect_id,
            assertion_id,
        } => Some(EngineEffect::ReleaseDisplaySleepAssertion {
            effect_id,
            assertion_id,
        }),
        phin_core::EngineEffect::AcquireLidOverride { effect_id } => {
            Some(EngineEffect::AcquireLidOverride { effect_id })
        }
        phin_core::EngineEffect::ReleaseLidOverride { effect_id } => {
            Some(EngineEffect::ReleaseLidOverride { effect_id })
        }
        phin_core::EngineEffect::SetBatteryLowPowerMode { effect_id, enabled } => {
            Some(EngineEffect::SetBatteryLowPowerMode { effect_id, enabled })
        }
        phin_core::EngineEffect::LockScreen => Some(EngineEffect::LockScreen),
        phin_core::EngineEffect::LockScreenAndConfirm { effect_id } => {
            Some(EngineEffect::LockScreenAndConfirm { effect_id })
        }
        phin_core::EngineEffect::DisplayOff => Some(EngineEffect::DisplayOff),
        phin_core::EngineEffect::SleepNow => Some(EngineEffect::SleepNow),
        phin_core::EngineEffect::NotifySafetyStopComing { reason, in_seconds } => {
            Some(EngineEffect::NotifySafetyStopComing {
                reason: reason.into(),
                in_seconds,
            })
        }
        phin_core::EngineEffect::NotifySafetyStopped { reason } => {
            Some(EngineEffect::NotifySafetyStopped {
                reason: reason.into(),
            })
        }
        phin_core::EngineEffect::AppendLog { .. } => None,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum LidGuidance {
    KeepOpen,
    YouCanCloseLid,
}

impl From<phin_core::LidGuidance> for LidGuidance {
    fn from(value: phin_core::LidGuidance) -> Self {
        match value {
            phin_core::LidGuidance::KeepOpen => Self::KeepOpen,
            phin_core::LidGuidance::YouCanCloseLid => Self::YouCanCloseLid,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum LidBlockerReason {
    NotAppleSiliconMacBook,
    UnsupportedMacOS,
    SelfTestNeeded,
    HelperNotApproved,
    PostUpdateCheck,
    DesktopSessionInactive,
    LidReadingUnavailable,
    PowerReadingUnavailable,
    BatteryReadingUnavailable,
    ThermalReadingUnavailable,
    BatteryFloor,
    Heat,
    ChargerRequired,
    ExternalDisplay,
    LidClosedDisabled,
    NoActiveSession,
    Checking,
    HelperUnavailable,
}

impl From<phin_core::LidBlockerReason> for LidBlockerReason {
    fn from(value: phin_core::LidBlockerReason) -> Self {
        match value {
            phin_core::LidBlockerReason::NotAppleSiliconMacBook => Self::NotAppleSiliconMacBook,
            phin_core::LidBlockerReason::UnsupportedMacOS => Self::UnsupportedMacOS,
            phin_core::LidBlockerReason::SelfTestNeeded => Self::SelfTestNeeded,
            phin_core::LidBlockerReason::HelperNotApproved => Self::HelperNotApproved,
            phin_core::LidBlockerReason::PostUpdateCheck => Self::PostUpdateCheck,
            phin_core::LidBlockerReason::DesktopSessionInactive => Self::DesktopSessionInactive,
            phin_core::LidBlockerReason::LidReadingUnavailable => Self::LidReadingUnavailable,
            phin_core::LidBlockerReason::PowerReadingUnavailable => Self::PowerReadingUnavailable,
            phin_core::LidBlockerReason::BatteryReadingUnavailable => {
                Self::BatteryReadingUnavailable
            }
            phin_core::LidBlockerReason::ThermalReadingUnavailable => {
                Self::ThermalReadingUnavailable
            }
            phin_core::LidBlockerReason::BatteryFloor => Self::BatteryFloor,
            phin_core::LidBlockerReason::Heat => Self::Heat,
            phin_core::LidBlockerReason::ChargerRequired => Self::ChargerRequired,
            phin_core::LidBlockerReason::ExternalDisplay => Self::ExternalDisplay,
            phin_core::LidBlockerReason::LidClosedDisabled => Self::LidClosedDisabled,
            phin_core::LidBlockerReason::NoActiveSession => Self::NoActiveSession,
            phin_core::LidBlockerReason::Checking => Self::Checking,
            phin_core::LidBlockerReason::HelperUnavailable => Self::HelperUnavailable,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct LidBlockerSnapshot {
    pub reason: LidBlockerReason,
    pub detail: String,
}

impl From<phin_core::LidBlockerSnapshot> for LidBlockerSnapshot {
    fn from(value: phin_core::LidBlockerSnapshot) -> Self {
        Self {
            reason: value.reason.into(),
            detail: value.detail,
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
    pub requested_lid_mode: LidModeRequest,
    pub effective_lid_closed: bool,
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
            requested_lid_mode: value.requested_lid_mode.into(),
            effective_lid_closed: value.effective_lid_closed,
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
    pub lid_blocker: Option<LidBlockerSnapshot>,
    pub lid_override_active: bool,
    pub lid_closed: Option<bool>,
    pub external_display_connected: Option<bool>,
    pub power_source: PowerSource,
    pub battery_percent: Option<u8>,
    pub thermal_state: Option<ThermalState>,
    pub battery_temperature_hundredths_celsius: Option<i32>,
    pub low_power_mode: Option<bool>,
    pub end_action: EndAction,
    pub keep_screen_on: bool,
    pub general_cap_seconds: Option<u64>,
    pub lid_open_battery_floor_percent: u8,
    pub lid_open_heat_limit: ThermalState,
    pub battery_temperature_limit_hundredths_celsius: i32,
    pub keep_awake_with_lid_closed: bool,
    pub turn_off_screen_and_lock: bool,
    pub lid_closed_only_when_plugged_in: bool,
    pub lid_closed_battery_floor_percent: u8,
    pub lid_closed_heat_limit: ThermalState,
    pub lid_closed_on_battery_cap_seconds: Option<u64>,
    pub use_low_power_mode_on_battery: bool,
    pub let_agents_use_lid_closed: bool,
    pub lid_closed_on_battery_elapsed_ms: u64,
    pub awake_period_started_at_continuous_ms: Option<u64>,
    pub cap_ends_at_continuous_ms: Option<u64>,
    pub cap_ends_at_unix_ms: Option<u64>,
    pub grace_ends_at_continuous_ms: Option<u64>,
    pub grace_ends_at_unix_ms: Option<u64>,
    pub stopping: Option<StoppingSnapshot>,
    pub last_stop: Option<LastStopSnapshot>,
    pub start_blocker: Option<StartBlockerSnapshot>,
    pub automatic_requests_paused: bool,
    pub last_error: Option<String>,
}

impl From<phin_core::EngineSnapshot> for EngineSnapshot {
    fn from(value: phin_core::EngineSnapshot) -> Self {
        Self {
            lifecycle: value.lifecycle.into(),
            sessions: value.sessions.into_iter().map(Into::into).collect(),
            lid_guidance: value.lid_guidance.into(),
            lid_blocker: value.lid_blocker.map(Into::into),
            lid_override_active: value.lid_override_active,
            lid_closed: value.lid_closed,
            external_display_connected: value.external_display_connected,
            power_source: value.power_source.into(),
            battery_percent: value.battery_percent,
            thermal_state: value.thermal_state.map(Into::into),
            battery_temperature_hundredths_celsius: value.battery_temperature_hundredths_celsius,
            low_power_mode: value.low_power_mode,
            end_action: value.end_action.into(),
            keep_screen_on: value.keep_screen_on,
            general_cap_seconds: value.general_cap_seconds,
            lid_open_battery_floor_percent: value.lid_open_battery_floor_percent,
            lid_open_heat_limit: value.lid_open_heat_limit.into(),
            battery_temperature_limit_hundredths_celsius: value
                .battery_temperature_limit_hundredths_celsius,
            keep_awake_with_lid_closed: value.keep_awake_with_lid_closed,
            turn_off_screen_and_lock: value.turn_off_screen_and_lock,
            lid_closed_only_when_plugged_in: value.lid_closed_only_when_plugged_in,
            lid_closed_battery_floor_percent: value.lid_closed_battery_floor_percent,
            lid_closed_heat_limit: value.lid_closed_heat_limit.into(),
            lid_closed_on_battery_cap_seconds: value.lid_closed_on_battery_cap_seconds,
            use_low_power_mode_on_battery: value.use_low_power_mode_on_battery,
            let_agents_use_lid_closed: value.let_agents_use_lid_closed,
            lid_closed_on_battery_elapsed_ms: value.lid_closed_on_battery_elapsed_ms,
            awake_period_started_at_continuous_ms: value.awake_period_started_at_continuous_ms,
            cap_ends_at_continuous_ms: value.cap_ends_at_continuous_ms,
            cap_ends_at_unix_ms: value.cap_ends_at_unix_ms,
            grace_ends_at_continuous_ms: value.grace_ends_at_continuous_ms,
            grace_ends_at_unix_ms: value.grace_ends_at_unix_ms,
            stopping: value.stopping.map(Into::into),
            last_stop: value.last_stop.map(Into::into),
            start_blocker: value.start_blocker.map(Into::into),
            automatic_requests_paused: value.automatic_requests_paused,
            last_error: value.last_error,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Error)]
#[uniffi(flat_error)]
pub enum PhinBridgeError {
    Socket(String),
    LidBlocked(String),
}

impl Display for PhinBridgeError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Socket(message) | Self::LidBlocked(message) => formatter.write_str(message),
        }
    }
}

impl Error for PhinBridgeError {}

#[derive(Debug, uniffi::Object)]
pub struct PhinEngineBridge {
    engine: Arc<Mutex<phin_core::PhinEngine>>,
    socket_server: Mutex<Option<phin_ipc::PhinSocketServer>>,
    store: Mutex<Option<phin_store::PhinStore>>,
    boot_session_uuid: String,
    restored_session_state: Mutex<bool>,
}

#[uniffi::export]
impl PhinEngineBridge {
    #[uniffi::constructor]
    pub fn new() -> Arc<Self> {
        Self::new_with_store_directory(&phin_store::default_store_directory())
    }

    pub fn restore_saved_state(&self, at: EngineTime) -> Vec<EngineEffect> {
        let stored = {
            let mut restored = self
                .restored_session_state
                .lock()
                .expect("phin restore mutex poisoned");
            if *restored {
                None
            } else {
                *restored = true;
                self.load_stored_sessions()
            }
        };
        let effects = {
            let mut engine = self.engine();
            stored.map_or_else(Vec::new, |(stored_boot_uuid, state)| {
                engine.restore_persistent_state(
                    state,
                    at.into(),
                    !self.boot_session_uuid.is_empty()
                        && stored_boot_uuid == self.boot_session_uuid,
                    &[],
                )
            })
        };
        self.finish_core_effects(effects)
    }

    pub fn start_user_session(
        &self,
        duration_seconds: Option<u64>,
        at: EngineTime,
    ) -> Vec<EngineEffect> {
        self.with_core_effects(|engine| engine.start_user_session(duration_seconds, at.into()))
    }

    pub fn start_user_session_with_lid_mode(
        &self,
        duration_seconds: Option<u64>,
        lid_mode: LidModeRequest,
        at: EngineTime,
    ) -> Result<Vec<EngineEffect>, PhinBridgeError> {
        let result = {
            let mut engine = self.engine();
            engine.start_user_session_with_lid_mode(duration_seconds, lid_mode.into(), at.into())
        };
        match result {
            Ok(effects) => Ok(self.finish_core_effects(effects)),
            Err(blocker) => Err(PhinBridgeError::LidBlocked(format!(
                "{}: {}",
                blocker.reason.as_str(),
                blocker.detail
            ))),
        }
    }

    pub fn start_user_session_until(
        &self,
        target_unix_ms: u64,
        at: EngineTime,
    ) -> Vec<EngineEffect> {
        self.with_core_effects(|engine| engine.start_user_session_until(target_unix_ms, at.into()))
    }

    pub fn extend_user_session(&self, seconds: u64, at: EngineTime) -> Vec<EngineEffect> {
        self.with_core_effects(|engine| engine.extend_user_session(seconds, at.into()))
    }

    pub fn refresh_user_session(&self, duration_seconds: u64, at: EngineTime) -> Vec<EngineEffect> {
        self.with_core_effects(|engine| engine.refresh_user_session(duration_seconds, at.into()))
    }

    pub fn stop_all_sessions(&self, at: EngineTime) -> Vec<EngineEffect> {
        self.with_core_effects(|engine| engine.stop_all_sessions(at.into()))
    }

    pub fn resume_automatic_requests(&self, at: EngineTime) -> Vec<EngineEffect> {
        self.with_core_effects(|engine| engine.resume_automatic_requests(at.into()))
    }

    pub fn system_sleep_occurred(
        &self,
        at: EngineTime,
        live_processes: Vec<ProcessIdentity>,
    ) -> Vec<EngineEffect> {
        let live_processes: Vec<_> = live_processes.into_iter().map(Into::into).collect();
        self.with_core_effects(|engine| engine.system_sleep_occurred(at.into(), &live_processes))
    }

    pub fn tick(&self, at: EngineTime) -> Vec<EngineEffect> {
        self.with_core_effects(|engine| engine.tick(at.into()))
    }

    pub fn idle_assertion_applied(
        &self,
        effect_id: u64,
        assertion_id: u32,
        at: EngineTime,
    ) -> Vec<EngineEffect> {
        self.with_core_effects(|engine| {
            engine.idle_assertion_applied(effect_id, assertion_id, at.into())
        })
    }

    pub fn idle_assertion_failed(
        &self,
        effect_id: u64,
        message: String,
        at: EngineTime,
    ) -> Vec<EngineEffect> {
        self.with_core_effects(|engine| engine.idle_assertion_failed(effect_id, message, at.into()))
    }

    pub fn display_assertion_applied(
        &self,
        effect_id: u64,
        assertion_id: u32,
        at: EngineTime,
    ) -> Vec<EngineEffect> {
        self.with_core_effects(|engine| {
            engine.display_assertion_applied(effect_id, assertion_id, at.into())
        })
    }

    pub fn display_assertion_failed(
        &self,
        effect_id: u64,
        message: String,
        at: EngineTime,
    ) -> Vec<EngineEffect> {
        self.with_core_effects(|engine| {
            engine.display_assertion_failed(effect_id, message, at.into())
        })
    }

    pub fn power_source_changed(&self, source: PowerSource, at: EngineTime) -> Vec<EngineEffect> {
        self.with_core_effects(|engine| engine.power_source_changed(source.into(), at.into()))
    }

    pub fn power_facts_changed(
        &self,
        source: PowerSource,
        battery_percent: Option<u8>,
        at: EngineTime,
    ) -> Vec<EngineEffect> {
        self.with_core_effects(|engine| {
            engine.power_facts_changed(source.into(), battery_percent, at.into())
        })
    }

    pub fn thermal_state_changed(&self, state: ThermalState, at: EngineTime) -> Vec<EngineEffect> {
        self.with_core_effects(|engine| engine.thermal_state_changed(state.into(), at.into()))
    }

    pub fn battery_temperature_changed(
        &self,
        hundredths_celsius: Option<i32>,
        at: EngineTime,
    ) -> Vec<EngineEffect> {
        self.with_core_effects(|engine| {
            engine.battery_temperature_changed(hundredths_celsius, at.into())
        })
    }

    pub fn low_power_mode_changed(&self, enabled: bool, at: EngineTime) -> Vec<EngineEffect> {
        self.with_core_effects(|engine| engine.low_power_mode_changed(enabled, at.into()))
    }

    pub fn set_lid_open_battery_floor_percent(
        &self,
        percent: u8,
        at: EngineTime,
    ) -> Vec<EngineEffect> {
        self.with_core_effects(|engine| {
            engine.set_lid_open_battery_floor_percent(percent, at.into())
        })
    }

    pub fn set_lid_open_heat_limit(
        &self,
        limit: ThermalState,
        at: EngineTime,
    ) -> Vec<EngineEffect> {
        self.with_core_effects(|engine| engine.set_lid_open_heat_limit(limit.into(), at.into()))
    }

    pub fn set_battery_temperature_limit_hundredths_celsius(
        &self,
        hundredths_celsius: i32,
        at: EngineTime,
    ) -> Vec<EngineEffect> {
        self.with_core_effects(|engine| {
            engine.set_battery_temperature_limit_hundredths_celsius(hundredths_celsius, at.into())
        })
    }

    pub fn external_display_changed(&self, connected: bool, at: EngineTime) -> Vec<EngineEffect> {
        self.with_core_effects(|engine| engine.external_display_changed(connected, at.into()))
    }

    pub fn lid_eligibility_facts_changed(
        &self,
        facts: LidEligibilityFacts,
        at: EngineTime,
    ) -> Vec<EngineEffect> {
        self.with_core_effects(|engine| {
            engine.lid_eligibility_facts_changed(facts.into(), at.into())
        })
    }

    pub fn lid_override_acquired(&self, effect_id: u64, at: EngineTime) -> Vec<EngineEffect> {
        self.with_core_effects(|engine| engine.lid_override_acquired(effect_id, at.into()))
    }

    pub fn lid_override_acquire_failed(
        &self,
        effect_id: u64,
        message: String,
        at: EngineTime,
    ) -> Vec<EngineEffect> {
        self.with_core_effects(|engine| {
            engine.lid_override_acquire_failed(effect_id, message, at.into())
        })
    }

    pub fn lid_override_released(&self, effect_id: u64, at: EngineTime) -> Vec<EngineEffect> {
        self.with_core_effects(|engine| engine.lid_override_released(effect_id, at.into()))
    }

    pub fn lid_override_release_failed(
        &self,
        effect_id: u64,
        message: String,
        at: EngineTime,
    ) -> Vec<EngineEffect> {
        self.with_core_effects(|engine| {
            engine.lid_override_release_failed(effect_id, message, at.into())
        })
    }

    pub fn battery_low_power_mode_applied(
        &self,
        effect_id: u64,
        enabled: bool,
        at: EngineTime,
    ) -> Vec<EngineEffect> {
        self.with_core_effects(|engine| {
            engine.battery_low_power_mode_applied(effect_id, enabled, at.into())
        })
    }

    pub fn battery_low_power_mode_failed(
        &self,
        effect_id: u64,
        message: String,
        at: EngineTime,
    ) -> Vec<EngineEffect> {
        self.with_core_effects(|engine| {
            engine.battery_low_power_mode_failed(effect_id, message, at.into())
        })
    }

    pub fn lock_screen_confirmed(&self, effect_id: u64, at: EngineTime) -> Vec<EngineEffect> {
        self.with_core_effects(|engine| engine.lock_screen_confirmed(effect_id, at.into()))
    }

    pub fn lock_screen_confirmation_failed(
        &self,
        effect_id: u64,
        at: EngineTime,
    ) -> Vec<EngineEffect> {
        self.with_core_effects(|engine| {
            engine.lock_screen_confirmation_failed(effect_id, at.into())
        })
    }

    pub fn lid_state_changed(&self, closed: bool, at: EngineTime) -> Vec<EngineEffect> {
        self.with_core_effects(|engine| engine.lid_state_changed(closed, at.into()))
    }

    pub fn lid_reading_changed(&self, closed: Option<bool>, at: EngineTime) -> Vec<EngineEffect> {
        self.with_core_effects(|engine| engine.lid_reading_changed(closed, at.into()))
    }

    pub fn set_end_action(&self, action: EndAction) {
        self.mutate_core(|engine| engine.set_end_action(action.into()));
    }

    pub fn set_general_cap(&self, seconds: Option<u64>, at: EngineTime) -> Vec<EngineEffect> {
        self.with_core_effects(|engine| engine.set_general_cap(seconds, at.into()))
    }

    pub fn set_keep_screen_on(&self, enabled: bool, at: EngineTime) -> Vec<EngineEffect> {
        self.with_core_effects(|engine| engine.set_keep_screen_on(enabled, at.into()))
    }

    pub fn set_keep_awake_with_lid_closed(
        &self,
        enabled: bool,
        at: EngineTime,
    ) -> Vec<EngineEffect> {
        self.with_core_effects(|engine| engine.set_keep_awake_with_lid_closed(enabled, at.into()))
    }

    pub fn set_turn_off_screen_and_lock(&self, enabled: bool) {
        self.mutate_core(|engine| engine.set_turn_off_screen_and_lock(enabled));
    }

    pub fn set_lid_closed_only_when_plugged_in(
        &self,
        enabled: bool,
        at: EngineTime,
    ) -> Vec<EngineEffect> {
        self.with_core_effects(|engine| {
            engine.set_lid_closed_only_when_plugged_in(enabled, at.into())
        })
    }

    pub fn set_lid_closed_battery_floor_percent(
        &self,
        percent: u8,
        at: EngineTime,
    ) -> Vec<EngineEffect> {
        self.with_core_effects(|engine| {
            engine.set_lid_closed_battery_floor_percent(percent, at.into())
        })
    }

    pub fn set_lid_closed_heat_limit(
        &self,
        limit: ThermalState,
        at: EngineTime,
    ) -> Vec<EngineEffect> {
        self.with_core_effects(|engine| engine.set_lid_closed_heat_limit(limit.into(), at.into()))
    }

    pub fn set_lid_closed_on_battery_cap(
        &self,
        seconds: Option<u64>,
        at: EngineTime,
    ) -> Vec<EngineEffect> {
        self.with_core_effects(|engine| engine.set_lid_closed_on_battery_cap(seconds, at.into()))
    }

    pub fn set_use_low_power_mode_on_battery(
        &self,
        enabled: bool,
        at: EngineTime,
    ) -> Vec<EngineEffect> {
        self.with_core_effects(|engine| {
            engine.set_use_low_power_mode_on_battery(enabled, at.into())
        })
    }

    pub fn set_let_agents_use_lid_closed(
        &self,
        enabled: bool,
        at: EngineTime,
    ) -> Vec<EngineEffect> {
        self.with_core_effects(|engine| engine.set_let_agents_use_lid_closed(enabled, at.into()))
    }

    pub fn snapshot(&self) -> EngineSnapshot {
        self.engine().snapshot().into()
    }

    pub fn start_socket_server(&self) -> Result<(), PhinBridgeError> {
        let path = std::env::var_os("PHIN_SOCKET_PATH")
            .map(PathBuf::from)
            .unwrap_or_else(phin_ipc::default_socket_path);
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
    pub(crate) fn new_with_store_directory(root: &Path) -> Arc<Self> {
        let store = match phin_store::PhinStore::open(root) {
            Ok(store) => Some(store),
            Err(error) => {
                eprintln!("phin: couldn't open the state store: {error}");
                None
            }
        };
        let settings = store
            .as_ref()
            .and_then(|store| store.load_settings().ok())
            .unwrap_or_default();
        let mut engine = phin_core::PhinEngine::new();
        engine.apply_settings(
            settings,
            phin_core::EngineTime {
                continuous_ms: 0,
                unix_ms: 0,
            },
        );
        Arc::new(Self {
            engine: Arc::new(Mutex::new(engine)),
            socket_server: Mutex::new(None),
            store: Mutex::new(store),
            boot_session_uuid: phin_store::boot_session_uuid().unwrap_or_default(),
            restored_session_state: Mutex::new(false),
        })
    }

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

    fn with_core_effects(
        &self,
        operation: impl FnOnce(&mut phin_core::PhinEngine) -> Vec<phin_core::EngineEffect>,
    ) -> Vec<EngineEffect> {
        let effects = {
            let mut engine = self.engine();
            operation(&mut engine)
        };
        self.finish_core_effects(effects)
    }

    fn mutate_core(&self, operation: impl FnOnce(&mut phin_core::PhinEngine)) {
        {
            let mut engine = self.engine();
            operation(&mut engine);
        }
        let _ = self.finish_core_effects(Vec::new());
    }

    fn finish_core_effects(&self, effects: Vec<phin_core::EngineEffect>) -> Vec<EngineEffect> {
        let mut external_effects = Vec::new();
        for effect in effects {
            if let phin_core::EngineEffect::AppendLog { entry } = effect {
                self.append_log(&entry);
            } else if let Some(effect) = external_effect(effect) {
                external_effects.push(effect);
            }
        }
        self.persist_current_state();
        external_effects
    }

    fn persist_current_state(&self) {
        let (settings, state) = {
            let engine = self.engine();
            (engine.settings(), engine.persistent_state())
        };
        let restore_complete = *self
            .restored_session_state
            .lock()
            .expect("phin restore mutex poisoned");
        self.with_store(|store| {
            if let Err(error) = store.save_settings(settings) {
                eprintln!("phin: couldn't save settings: {error}");
            }
            if restore_complete
                && let Err(error) = store.save_sessions(&self.boot_session_uuid, &state)
            {
                eprintln!("phin: couldn't save sessions: {error}");
            }
        });
    }

    fn append_log(&self, entry: &phin_core::LogEntry) {
        self.with_store(|store| {
            if let Err(error) = store.append_log(entry, entry.at_unix_ms) {
                eprintln!("phin: couldn't append to the local log: {error}");
            }
        });
    }

    fn load_stored_sessions(&self) -> Option<(String, phin_core::PersistentEngineState)> {
        self.store
            .lock()
            .expect("phin store mutex poisoned")
            .as_mut()
            .and_then(|store| store.load_sessions().ok().flatten())
    }

    fn with_store(&self, operation: impl FnOnce(&mut phin_store::PhinStore)) {
        if let Some(store) = self
            .store
            .lock()
            .expect("phin store mutex poisoned")
            .as_mut()
        {
            operation(store);
        }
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
        let store_root = test_store_root("socket");
        let engine = PhinEngineBridge::new_with_store_directory(&store_root);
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
        let _ = std::fs::remove_dir_all(store_root);
    }

    #[test]
    fn bridge_exposes_engine_commands_and_snapshots() {
        let store_root = test_store_root("commands");
        let engine = PhinEngineBridge::new_with_store_directory(&store_root);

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
        let _ = std::fs::remove_dir_all(store_root);
    }

    fn test_store_root(name: &str) -> std::path::PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!(
            "phin-ffi-store-{name}-{}-{nanos}",
            std::process::id()
        ))
    }

    #[test]
    fn bridge_restores_a_same_boot_session_from_the_store() {
        let root = test_store_root("restart");
        let start = at(1_000, 1_796_516_641_000);
        let original_end;
        {
            let first = PhinEngineBridge::new_with_store_directory(&root);
            first.restore_saved_state(at(0, 1_796_516_640_000));
            let effects = first.start_user_session(Some(3_600), start);
            let EngineEffect::CreateIdleSleepAssertion { effect_id, .. } = effects[0] else {
                panic!("expected an idle assertion creation effect");
            };
            first.idle_assertion_applied(effect_id, 42, start);
            original_end = first.snapshot().sessions[0].ends_at_continuous_ms;
        }

        let second = PhinEngineBridge::new_with_store_directory(&root);
        second.power_facts_changed(
            PowerSource::PowerAdapter,
            Some(100),
            at(60_500, 1_796_516_700_500),
        );
        let effects = second.restore_saved_state(at(61_000, 1_796_516_701_000));
        let snapshot = second.snapshot();

        assert!(matches!(
            effects.first(),
            Some(EngineEffect::CreateIdleSleepAssertion { .. })
        ));
        assert_eq!(snapshot.sessions.len(), 1);
        assert_eq!(snapshot.sessions[0].session_id, "user-1");
        assert_eq!(snapshot.sessions[0].ends_at_continuous_ms, original_end);
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn bridge_saves_settings_and_appends_start_and_stop_history() {
        let root = test_store_root("files");
        let engine = PhinEngineBridge::new_with_store_directory(&root);
        let start = at(1_000, 1_796_516_641_000);
        engine.restore_saved_state(at(0, 1_796_516_640_000));

        engine.set_end_action(EndAction::LockScreen);
        engine.set_keep_awake_with_lid_closed(false, start);
        engine.set_turn_off_screen_and_lock(false);
        engine.set_lid_closed_only_when_plugged_in(true, start);
        engine.set_lid_closed_battery_floor_percent(40, start);
        engine.set_lid_closed_heat_limit(ThermalState::Serious, start);
        engine.set_lid_closed_on_battery_cap(Some(3_600), start);
        engine.set_use_low_power_mode_on_battery(false, start);
        engine.set_let_agents_use_lid_closed(false, start);
        engine.start_user_session(Some(60), start);
        engine.stop_all_sessions(at(2_000, 1_796_516_642_000));

        let settings = std::fs::read_to_string(root.join("settings.json")).unwrap();
        let settings_json: serde_json::Value = serde_json::from_str(&settings).unwrap();
        assert_eq!(settings_json["version"], 1);
        assert_eq!(settings_json["end_action"], "lock_screen");
        assert_eq!(settings_json["keep_awake_with_lid_closed"], false);
        assert_eq!(settings_json["turn_off_screen_and_lock"], false);
        assert_eq!(settings_json["lid_closed_only_when_plugged_in"], true);
        assert_eq!(settings_json["lid_closed_battery_floor_percent"], 40);
        assert_eq!(settings_json["lid_closed_heat_limit"], "serious");
        assert_eq!(settings_json["lid_closed_on_battery_cap_seconds"], 3_600);
        assert_eq!(settings_json["use_low_power_mode_on_battery"], false);
        assert_eq!(settings_json["let_agents_use_lid_closed"], false);

        let reloaded = PhinEngineBridge::new_with_store_directory(&root);
        let snapshot = reloaded.snapshot();
        assert!(!snapshot.keep_awake_with_lid_closed);
        assert!(!snapshot.turn_off_screen_and_lock);
        assert!(snapshot.lid_closed_only_when_plugged_in);
        assert_eq!(snapshot.lid_closed_battery_floor_percent, 40);
        assert_eq!(snapshot.lid_closed_heat_limit, ThermalState::Serious);
        assert_eq!(snapshot.lid_closed_on_battery_cap_seconds, Some(3_600));
        assert!(!snapshot.use_low_power_mode_on_battery);
        assert!(!snapshot.let_agents_use_lid_closed);
        let history = std::fs::read_to_string(root.join("history.jsonl")).unwrap();
        assert!(history.contains(r#""kind":"session_started"#));
        assert!(history.contains(r#""kind":"session_stopped"#));
        assert!(history.contains(r#""reason":"user_stop"#));
        let _ = std::fs::remove_dir_all(root);
    }
}
