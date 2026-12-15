use serde::{Deserialize, Serialize};

pub type ContinuousMillis = u64;
pub type UnixMillis = u64;

pub const DEFAULT_GENERAL_CAP_SECONDS: u64 = 12 * 60 * 60;
pub const GRACE_SECONDS: u64 = 3 * 60;
pub const CAP_WARNING_SECONDS: u64 = 60;
pub const SAFETY_WARNING_SECONDS: u64 = 60;
pub const SAFETY_CONDITION_SECONDS: u64 = 3 * 60;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct EngineTime {
    pub continuous_ms: ContinuousMillis,
    pub unix_ms: UnixMillis,
}

impl EngineTime {
    pub fn after_seconds(self, seconds: u64) -> Self {
        let milliseconds = seconds.saturating_mul(1_000);
        Self {
            continuous_ms: self.continuous_ms.saturating_add(milliseconds),
            unix_ms: self.unix_ms.saturating_add(milliseconds),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionLifecycleState {
    Idle,
    Starting,
    Active,
    Warning,
    Grace,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionState {
    Starting,
    Active,
    Warning,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SessionOwner {
    User,
    Agent,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProcessIdentity {
    pub pid: u32,
    pub start_identity: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PowerSource {
    Unknown,
    PowerAdapter,
    Battery,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ThermalState {
    Nominal,
    Fair,
    Serious,
    Critical,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EndAction {
    SleepAsUsual,
    LockScreen,
    SleepNow,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StopReason {
    Timer,
    UserStop,
    MaxTime,
    BatteryFloor,
    Heat,
    BatteryTemp,
    #[serde(rename = "mac_slept")]
    MacSleep,
}

impl StopReason {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Timer => "timer",
            Self::UserStop => "user_stop",
            Self::MaxTime => "max_time",
            Self::BatteryFloor => "battery_floor",
            Self::Heat => "heat",
            Self::BatteryTemp => "battery_temp",
            Self::MacSleep => "mac_slept",
        }
    }

    fn detail(self) -> &'static str {
        match self {
            Self::Timer => "the session timer ended",
            Self::UserStop => "stopped from the Phin menu",
            Self::MaxTime => "the awake-time limit was reached",
            Self::BatteryFloor => "the battery limit was reached",
            Self::Heat => "the heat limit was reached",
            Self::BatteryTemp => "the battery temperature limit was reached",
            Self::MacSleep => "your Mac went to sleep",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LogEventKind {
    SessionStarted,
    SessionStopped,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LogEntry {
    pub at_unix_ms: UnixMillis,
    pub kind: LogEventKind,
    pub session_id: String,
    pub owner: SessionOwner,
    pub reason: Option<StopReason>,
    pub detail: Option<String>,
    pub ends_at_unix_ms: Option<UnixMillis>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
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
    AppendLog {
        entry: LogEntry,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LidGuidance {
    KeepOpenNotSetUp,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionSnapshot {
    pub session_id: String,
    pub owner: SessionOwner,
    pub state: SessionState,
    pub started_at_continuous_ms: ContinuousMillis,
    pub started_at_unix_ms: UnixMillis,
    pub ends_at_continuous_ms: Option<ContinuousMillis>,
    pub ends_at_unix_ms: Option<UnixMillis>,
    pub keeps_display_on: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoppingSnapshot {
    pub in_seconds: u64,
    pub reason: StopReason,
    pub detail: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LastStopSnapshot {
    pub at_unix_ms: UnixMillis,
    pub reason: StopReason,
    pub detail: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StartBlockerSnapshot {
    pub reason: StopReason,
    pub detail: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct EngineSettings {
    pub end_action: EndAction,
    pub general_cap_seconds: Option<u64>,
    pub keep_screen_on: bool,
    pub lid_open_battery_floor_percent: u8,
    pub lid_open_heat_limit: ThermalState,
    pub battery_temperature_limit_hundredths_celsius: i32,
}

impl Default for EngineSettings {
    fn default() -> Self {
        Self {
            end_action: EndAction::SleepAsUsual,
            general_cap_seconds: Some(DEFAULT_GENERAL_CAP_SECONDS),
            keep_screen_on: true,
            lid_open_battery_floor_percent: 20,
            lid_open_heat_limit: ThermalState::Serious,
            battery_temperature_limit_hundredths_celsius: 4_500,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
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
    pub general_cap_seconds: Option<u64>,
    pub lid_open_battery_floor_percent: u8,
    pub lid_open_heat_limit: ThermalState,
    pub battery_temperature_limit_hundredths_celsius: i32,
    pub awake_period_started_at_continuous_ms: Option<ContinuousMillis>,
    pub cap_ends_at_continuous_ms: Option<ContinuousMillis>,
    pub cap_ends_at_unix_ms: Option<UnixMillis>,
    pub grace_ends_at_continuous_ms: Option<ContinuousMillis>,
    pub grace_ends_at_unix_ms: Option<UnixMillis>,
    pub stopping: Option<StoppingSnapshot>,
    pub last_stop: Option<LastStopSnapshot>,
    pub start_blocker: Option<StartBlockerSnapshot>,
    pub automatic_requests_paused: bool,
    pub last_error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PersistentSession {
    pub session_id: String,
    pub owner: SessionOwner,
    pub owner_process: Option<ProcessIdentity>,
    pub started_at: EngineTime,
    pub ends_at: Option<EngineTime>,
    pub keeps_display_on: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PersistentEngineState {
    pub sessions: Vec<PersistentSession>,
    pub awake_period_started_at: Option<EngineTime>,
    pub grace_ends_at: Option<EngineTime>,
    pub last_stop: Option<LastStopSnapshot>,
    pub automatic_requests_paused: bool,
    pub next_user_session_number: u64,
    pub next_agent_session_number: u64,
    pub battery_floor_warning_started_at: Option<EngineTime>,
    pub heat_warning_started_at: Option<EngineTime>,
    pub battery_temperature_since: Option<EngineTime>,
    pub battery_temperature_warning_started_at: Option<EngineTime>,
}

#[derive(Debug, Clone)]
struct Session {
    session_id: String,
    owner: SessionOwner,
    owner_process: Option<ProcessIdentity>,
    started_at: EngineTime,
    ends_at: Option<EngineTime>,
    keeps_display_on: bool,
}

#[derive(Debug)]
pub struct PhinEngine {
    next_effect_id: u64,
    sessions: Vec<Session>,
    awake_period_started_at: Option<EngineTime>,
    pending_idle_apply_effect_id: Option<u64>,
    active_idle_assertion_id: Option<u32>,
    pending_display_apply_effect_id: Option<u64>,
    active_display_assertion_id: Option<u32>,
    grace_ends_at: Option<EngineTime>,
    last_error: Option<String>,
    last_stop: Option<LastStopSnapshot>,
    last_time: EngineTime,
    next_user_session_number: u64,
    next_agent_session_number: u64,
    general_cap_seconds: Option<u64>,
    end_action: EndAction,
    keep_screen_on: bool,
    power_source: PowerSource,
    battery_percent: Option<u8>,
    thermal_state: Option<ThermalState>,
    battery_temperature_hundredths_celsius: Option<i32>,
    low_power_mode: Option<bool>,
    lid_open_battery_floor_percent: u8,
    lid_open_heat_limit: ThermalState,
    battery_temperature_limit_hundredths_celsius: i32,
    battery_floor_warning_started_at: Option<EngineTime>,
    heat_warning_started_at: Option<EngineTime>,
    battery_temperature_since: Option<EngineTime>,
    battery_temperature_warning_started_at: Option<EngineTime>,
    lid_closed: Option<bool>,
    automatic_requests_paused: bool,
}

impl PhinEngine {
    pub fn new() -> Self {
        Self {
            next_effect_id: 1,
            sessions: Vec::new(),
            awake_period_started_at: None,
            pending_idle_apply_effect_id: None,
            active_idle_assertion_id: None,
            pending_display_apply_effect_id: None,
            active_display_assertion_id: None,
            grace_ends_at: None,
            last_error: None,
            last_stop: None,
            last_time: EngineTime {
                continuous_ms: 0,
                unix_ms: 0,
            },
            next_user_session_number: 1,
            next_agent_session_number: 1,
            general_cap_seconds: Some(DEFAULT_GENERAL_CAP_SECONDS),
            end_action: EndAction::SleepAsUsual,
            keep_screen_on: true,
            power_source: PowerSource::Unknown,
            battery_percent: None,
            thermal_state: None,
            battery_temperature_hundredths_celsius: None,
            low_power_mode: None,
            lid_open_battery_floor_percent: 20,
            lid_open_heat_limit: ThermalState::Serious,
            battery_temperature_limit_hundredths_celsius: 4_500,
            battery_floor_warning_started_at: None,
            heat_warning_started_at: None,
            battery_temperature_since: None,
            battery_temperature_warning_started_at: None,
            lid_closed: None,
            automatic_requests_paused: false,
        }
    }

    pub fn start_user_session(
        &mut self,
        duration_seconds: Option<u64>,
        at: EngineTime,
    ) -> Vec<EngineEffect> {
        let requested_end = duration_seconds.map(|seconds| at.after_seconds(seconds));
        self.start_user_session_with_end(requested_end, at)
    }

    pub fn start_user_session_until(
        &mut self,
        target_unix_ms: UnixMillis,
        at: EngineTime,
    ) -> Vec<EngineEffect> {
        let duration_ms = target_unix_ms.saturating_sub(at.unix_ms);
        let requested_end = EngineTime {
            continuous_ms: at.continuous_ms.saturating_add(duration_ms),
            unix_ms: target_unix_ms,
        };
        self.start_user_session_with_end(Some(requested_end), at)
    }

    fn start_user_session_with_end(
        &mut self,
        requested_end: Option<EngineTime>,
        at: EngineTime,
    ) -> Vec<EngineEffect> {
        self.last_time = at;
        if self.start_blocker().is_some() {
            return Vec::new();
        }
        self.automatic_requests_paused = false;
        self.grace_ends_at = None;
        if self.awake_period_started_at.is_none() {
            self.awake_period_started_at = Some(at);
        }

        let ends_at = requested_end.map(|end| self.clamp_to_cap(end));
        let session_id = format!("user-{}", self.next_user_session_number);
        self.next_user_session_number += 1;
        let started_log =
            Self::started_log_entry(session_id.clone(), SessionOwner::User, ends_at, at);
        self.sessions.push(Session {
            session_id,
            owner: SessionOwner::User,
            owner_process: None,
            started_at: at,
            ends_at,
            keeps_display_on: self.keep_screen_on,
        });
        self.last_error = None;

        let mut effects = Vec::new();
        if self.active_idle_assertion_id.is_none() && self.pending_idle_apply_effect_id.is_none() {
            let effect_id = self.take_next_effect_id();
            self.pending_idle_apply_effect_id = Some(effect_id);
            effects.push(EngineEffect::CreateIdleSleepAssertion {
                effect_id,
                assertion_name: "Phin: Keep awake".to_string(),
            });
        }
        effects.extend(self.sync_display_assertion());
        effects.push(EngineEffect::AppendLog { entry: started_log });
        effects
    }

    pub fn start_agent_session(
        &mut self,
        duration_seconds: Option<u64>,
        process: ProcessIdentity,
        at: EngineTime,
    ) -> Vec<EngineEffect> {
        self.last_time = at;
        if self.automatic_requests_paused || self.start_blocker().is_some() {
            return Vec::new();
        }
        self.grace_ends_at = None;
        if self.awake_period_started_at.is_none() {
            self.awake_period_started_at = Some(at);
        }

        let ends_at = duration_seconds.map(|seconds| self.clamp_to_cap(at.after_seconds(seconds)));
        let session_id = format!("agent-{}", self.next_agent_session_number);
        self.next_agent_session_number += 1;
        let started_log =
            Self::started_log_entry(session_id.clone(), SessionOwner::Agent, ends_at, at);
        self.sessions.push(Session {
            session_id,
            owner: SessionOwner::Agent,
            owner_process: Some(process),
            started_at: at,
            ends_at,
            keeps_display_on: false,
        });
        self.last_error = None;

        let mut effects = Vec::new();
        if self.active_idle_assertion_id.is_none() && self.pending_idle_apply_effect_id.is_none() {
            let effect_id = self.take_next_effect_id();
            self.pending_idle_apply_effect_id = Some(effect_id);
            effects.push(EngineEffect::CreateIdleSleepAssertion {
                effect_id,
                assertion_name: "Phin: Keep awake".to_string(),
            });
        }
        effects.extend(self.sync_display_assertion());
        effects.push(EngineEffect::AppendLog { entry: started_log });
        effects
    }

    pub fn extend_user_session(&mut self, seconds: u64, at: EngineTime) -> Vec<EngineEffect> {
        self.last_time = at;
        let Some(index) = self
            .sessions
            .iter()
            .enumerate()
            .filter(|(_, session)| session.owner == SessionOwner::User && session.ends_at.is_some())
            .max_by_key(|(_, session)| session.ends_at.map(|end| end.continuous_ms).unwrap_or(0))
            .map(|(index, _)| index)
        else {
            return Vec::new();
        };
        let Some(end) = self.sessions[index].ends_at else {
            return Vec::new();
        };
        let extension_ms = seconds.saturating_mul(1_000);
        let requested = EngineTime {
            continuous_ms: end.continuous_ms.saturating_add(extension_ms),
            unix_ms: end.unix_ms.saturating_add(extension_ms),
        };
        let clamped = self.clamp_to_cap(requested);
        self.sessions[index].ends_at = Some(clamped);
        Vec::new()
    }

    pub fn refresh_user_session(
        &mut self,
        duration_seconds: u64,
        at: EngineTime,
    ) -> Vec<EngineEffect> {
        self.last_time = at;
        let Some(index) = self
            .sessions
            .iter()
            .enumerate()
            .filter(|(_, session)| session.owner == SessionOwner::User && session.ends_at.is_some())
            .max_by_key(|(_, session)| session.ends_at.map(|end| end.continuous_ms).unwrap_or(0))
            .map(|(index, _)| index)
        else {
            return Vec::new();
        };
        let clamped = self.clamp_to_cap(at.after_seconds(duration_seconds));
        self.sessions[index].ends_at = Some(clamped);
        Vec::new()
    }

    pub fn stop_all_sessions(&mut self, at: EngineTime) -> Vec<EngineEffect> {
        self.last_time = at;
        let stopped_sessions = std::mem::take(&mut self.sessions);
        self.automatic_requests_paused = true;
        self.record_last_stop(StopReason::UserStop, at);
        let mut effects = self.release_awake_period();
        for session in stopped_sessions {
            effects.push(EngineEffect::AppendLog {
                entry: Self::stopped_log_entry(&session, StopReason::UserStop, None, at),
            });
        }
        effects
    }

    pub fn resume_automatic_requests(&mut self, at: EngineTime) -> Vec<EngineEffect> {
        self.last_time = at;
        self.automatic_requests_paused = false;
        Vec::new()
    }

    pub fn system_sleep_occurred(
        &mut self,
        at: EngineTime,
        live_processes: &[ProcessIdentity],
    ) -> Vec<EngineEffect> {
        self.last_time = at;
        self.automatic_requests_paused = false;
        let stopped_user_sessions: Vec<_> = self
            .sessions
            .iter()
            .filter(|session| session.owner == SessionOwner::User)
            .cloned()
            .collect();
        if !stopped_user_sessions.is_empty() {
            self.record_last_stop(StopReason::MacSleep, at);
        }
        self.sessions.retain(|session| {
            if session.owner == SessionOwner::User {
                return false;
            }
            let process_alive = session
                .owner_process
                .is_some_and(|process| live_processes.contains(&process));
            let within_deadline = session
                .ends_at
                .is_none_or(|end| end.continuous_ms > at.continuous_ms);
            process_alive && within_deadline
        });
        let mut effects = if self.sessions.is_empty() {
            self.release_awake_period()
        } else {
            self.awake_period_started_at = Some(at);
            self.grace_ends_at = None;
            self.battery_floor_warning_started_at = None;
            self.heat_warning_started_at = None;
            self.battery_temperature_since = None;
            self.battery_temperature_warning_started_at = None;
            self.sync_display_assertion()
        };
        for session in stopped_user_sessions {
            effects.push(EngineEffect::AppendLog {
                entry: Self::stopped_log_entry(&session, StopReason::MacSleep, None, at),
            });
        }
        effects
    }

    pub fn tick(&mut self, at: EngineTime) -> Vec<EngineEffect> {
        self.last_time = at;
        if self.awake_period_started_at.is_none() {
            return Vec::new();
        }

        let mut effects = self.update_safety_conditions(at);
        let safety_due = self.due_safety_stop(at);
        let cap_due = self
            .cap_end_at()
            .filter(|cap_end| at.continuous_ms >= cap_end.continuous_ms);
        let safety_is_earliest = match (safety_due.as_ref(), cap_due) {
            (Some((safety_deadline, _, _)), Some(cap_end)) => {
                safety_deadline.continuous_ms <= cap_end.continuous_ms
            }
            (Some(_), None) => true,
            _ => false,
        };
        if let (true, Some((_, reason, detail))) = (safety_is_earliest, safety_due) {
            effects.retain(|effect| !matches!(effect, EngineEffect::NotifySafetyStopComing { .. }));
            let stopped_sessions = std::mem::take(&mut self.sessions);
            self.grace_ends_at = None;
            self.record_last_stop_with_detail(reason, detail.clone(), at);
            for session in stopped_sessions {
                effects.push(EngineEffect::AppendLog {
                    entry: Self::stopped_log_entry(&session, reason, Some(detail.clone()), at),
                });
            }
            let mut end_effects = self.end_without_grace();
            let notification = EngineEffect::NotifySafetyStopped { reason };
            let end_action_index = end_effects
                .iter()
                .position(|effect| {
                    matches!(effect, EngineEffect::LockScreen | EngineEffect::SleepNow)
                })
                .unwrap_or(end_effects.len());
            end_effects.insert(end_action_index, notification);
            effects.extend(end_effects);
            return effects;
        }

        if cap_due.is_some() {
            effects.retain(|effect| !matches!(effect, EngineEffect::NotifySafetyStopComing { .. }));
            let stopped_sessions = std::mem::take(&mut self.sessions);
            self.grace_ends_at = None;
            self.record_last_stop(StopReason::MaxTime, at);
            for session in stopped_sessions {
                effects.push(EngineEffect::AppendLog {
                    entry: Self::stopped_log_entry(&session, StopReason::MaxTime, None, at),
                });
            }
            effects.extend(self.end_without_grace());
            return effects;
        }

        if let Some(grace_end) = self.grace_ends_at {
            if at.continuous_ms >= grace_end.continuous_ms {
                effects.extend(self.release_awake_period());
            }
            return effects;
        }

        let before = self.sessions.len();
        let (expired, remaining): (Vec<_>, Vec<_>) = std::mem::take(&mut self.sessions)
            .into_iter()
            .partition(|session| {
                session
                    .ends_at
                    .is_some_and(|end| at.continuous_ms >= end.continuous_ms)
            });
        self.sessions = remaining;
        if expired.is_empty() {
            debug_assert_eq!(self.sessions.len(), before);
            return effects;
        }
        for session in expired {
            effects.push(EngineEffect::AppendLog {
                entry: Self::stopped_log_entry(&session, StopReason::Timer, None, at),
            });
        }
        if self.sessions.is_empty() {
            effects.extend(self.finish_last_session_natural_end(at));
            effects
        } else {
            effects.extend(self.sync_display_assertion());
            effects
        }
    }

    pub fn idle_assertion_applied(
        &mut self,
        effect_id: u64,
        assertion_id: u32,
        at: EngineTime,
    ) -> Vec<EngineEffect> {
        self.last_time = at;
        if self.active_idle_assertion_id == Some(assertion_id) {
            return Vec::new();
        }
        if self.pending_idle_apply_effect_id == Some(effect_id)
            && (!self.sessions.is_empty() || self.grace_ends_at.is_some())
        {
            self.pending_idle_apply_effect_id = None;
            self.active_idle_assertion_id = Some(assertion_id);
            return self.sync_display_assertion();
        }

        let release_effect_id = self.take_next_effect_id();
        vec![EngineEffect::ReleaseIdleSleepAssertion {
            effect_id: release_effect_id,
            assertion_id,
        }]
    }

    pub fn idle_assertion_failed(
        &mut self,
        effect_id: u64,
        message: String,
        at: EngineTime,
    ) -> Vec<EngineEffect> {
        self.last_time = at;
        if self.pending_idle_apply_effect_id == Some(effect_id) {
            self.pending_idle_apply_effect_id = None;
            self.sessions.clear();
            self.last_error = Some(message);
            return self.release_awake_period();
        }
        Vec::new()
    }

    pub fn display_assertion_applied(
        &mut self,
        effect_id: u64,
        assertion_id: u32,
        at: EngineTime,
    ) -> Vec<EngineEffect> {
        self.last_time = at;
        if self.active_display_assertion_id == Some(assertion_id) {
            return Vec::new();
        }
        if self.pending_display_apply_effect_id == Some(effect_id)
            && self.should_hold_display_assertion()
        {
            self.pending_display_apply_effect_id = None;
            self.active_display_assertion_id = Some(assertion_id);
            return Vec::new();
        }

        let release_effect_id = self.take_next_effect_id();
        vec![EngineEffect::ReleaseDisplaySleepAssertion {
            effect_id: release_effect_id,
            assertion_id,
        }]
    }

    pub fn display_assertion_failed(
        &mut self,
        effect_id: u64,
        message: String,
        at: EngineTime,
    ) -> Vec<EngineEffect> {
        self.last_time = at;
        if self.pending_display_apply_effect_id == Some(effect_id) {
            self.pending_display_apply_effect_id = None;
            self.last_error = Some(message);
        }
        Vec::new()
    }

    pub fn power_source_changed(
        &mut self,
        source: PowerSource,
        at: EngineTime,
    ) -> Vec<EngineEffect> {
        let battery_percent = self.battery_percent;
        self.power_facts_changed(source, battery_percent, at)
    }

    pub fn power_facts_changed(
        &mut self,
        source: PowerSource,
        battery_percent: Option<u8>,
        at: EngineTime,
    ) -> Vec<EngineEffect> {
        self.power_source = source;
        self.battery_percent = battery_percent;
        self.fact_update_effects(at)
    }

    pub fn thermal_state_changed(
        &mut self,
        state: ThermalState,
        at: EngineTime,
    ) -> Vec<EngineEffect> {
        self.thermal_state = Some(state);
        self.fact_update_effects(at)
    }

    pub fn battery_temperature_changed(
        &mut self,
        hundredths_celsius: Option<i32>,
        at: EngineTime,
    ) -> Vec<EngineEffect> {
        self.battery_temperature_hundredths_celsius = hundredths_celsius;
        self.fact_update_effects(at)
    }

    pub fn low_power_mode_changed(&mut self, enabled: bool, at: EngineTime) -> Vec<EngineEffect> {
        self.low_power_mode = Some(enabled);
        self.tick(at)
    }

    pub fn set_lid_open_battery_floor_percent(
        &mut self,
        percent: u8,
        at: EngineTime,
    ) -> Vec<EngineEffect> {
        self.lid_open_battery_floor_percent = percent;
        self.fact_update_effects(at)
    }

    pub fn set_lid_open_heat_limit(
        &mut self,
        limit: ThermalState,
        at: EngineTime,
    ) -> Vec<EngineEffect> {
        self.lid_open_heat_limit = limit;
        self.fact_update_effects(at)
    }

    pub fn set_battery_temperature_limit_hundredths_celsius(
        &mut self,
        hundredths_celsius: i32,
        at: EngineTime,
    ) -> Vec<EngineEffect> {
        self.battery_temperature_limit_hundredths_celsius = hundredths_celsius;
        self.fact_update_effects(at)
    }

    pub fn lid_state_changed(&mut self, closed: bool, at: EngineTime) -> Vec<EngineEffect> {
        self.last_time = at;
        self.lid_closed = Some(closed);
        self.sync_display_assertion()
    }

    pub fn set_end_action(&mut self, action: EndAction) {
        self.end_action = action;
    }

    pub fn set_general_cap(&mut self, seconds: Option<u64>, at: EngineTime) -> Vec<EngineEffect> {
        self.general_cap_seconds = seconds;
        self.tick(at)
    }

    pub fn set_keep_screen_on(&mut self, enabled: bool, at: EngineTime) -> Vec<EngineEffect> {
        self.last_time = at;
        self.keep_screen_on = enabled;
        for session in &mut self.sessions {
            if session.owner == SessionOwner::User {
                session.keeps_display_on = enabled;
            }
        }
        self.sync_display_assertion()
    }

    pub fn settings(&self) -> EngineSettings {
        EngineSettings {
            end_action: self.end_action,
            general_cap_seconds: self.general_cap_seconds,
            keep_screen_on: self.keep_screen_on,
            lid_open_battery_floor_percent: self.lid_open_battery_floor_percent,
            lid_open_heat_limit: self.lid_open_heat_limit,
            battery_temperature_limit_hundredths_celsius: self
                .battery_temperature_limit_hundredths_celsius,
        }
    }

    pub fn apply_settings(
        &mut self,
        settings: EngineSettings,
        at: EngineTime,
    ) -> Vec<EngineEffect> {
        self.set_end_action(settings.end_action);
        let mut effects = self.set_general_cap(settings.general_cap_seconds, at);
        effects.extend(self.set_keep_screen_on(settings.keep_screen_on, at));
        effects.extend(
            self.set_lid_open_battery_floor_percent(settings.lid_open_battery_floor_percent, at),
        );
        effects.extend(self.set_lid_open_heat_limit(settings.lid_open_heat_limit, at));
        effects.extend(self.set_battery_temperature_limit_hundredths_celsius(
            settings.battery_temperature_limit_hundredths_celsius,
            at,
        ));
        effects
    }

    pub fn persistent_state(&self) -> PersistentEngineState {
        PersistentEngineState {
            sessions: self
                .sessions
                .iter()
                .map(|session| PersistentSession {
                    session_id: session.session_id.clone(),
                    owner: session.owner,
                    owner_process: session.owner_process,
                    started_at: session.started_at,
                    ends_at: session.ends_at,
                    keeps_display_on: session.keeps_display_on,
                })
                .collect(),
            awake_period_started_at: self.awake_period_started_at,
            grace_ends_at: self.grace_ends_at,
            last_stop: self.last_stop.clone(),
            automatic_requests_paused: self.automatic_requests_paused,
            next_user_session_number: self.next_user_session_number,
            next_agent_session_number: self.next_agent_session_number,
            battery_floor_warning_started_at: self.battery_floor_warning_started_at,
            heat_warning_started_at: self.heat_warning_started_at,
            battery_temperature_since: self.battery_temperature_since,
            battery_temperature_warning_started_at: self.battery_temperature_warning_started_at,
        }
    }

    pub fn restore_persistent_state(
        &mut self,
        state: PersistentEngineState,
        at: EngineTime,
        same_boot: bool,
        live_processes: &[ProcessIdentity],
    ) -> Vec<EngineEffect> {
        self.last_time = at;
        if !same_boot {
            return Vec::new();
        }

        self.last_stop = state.last_stop;
        self.automatic_requests_paused = state.automatic_requests_paused;
        self.next_user_session_number = state.next_user_session_number;
        self.next_agent_session_number = state.next_agent_session_number;
        self.grace_ends_at = state
            .grace_ends_at
            .filter(|end| end.continuous_ms > at.continuous_ms);
        self.sessions = state
            .sessions
            .into_iter()
            .filter(|session| {
                let owner_is_valid = match session.owner {
                    SessionOwner::User => true,
                    SessionOwner::Agent => session
                        .owner_process
                        .is_some_and(|process| live_processes.contains(&process)),
                };
                let within_deadline = session
                    .ends_at
                    .is_none_or(|end| end.continuous_ms > at.continuous_ms);
                owner_is_valid && within_deadline
            })
            .map(|session| Session {
                session_id: session.session_id,
                owner: session.owner,
                owner_process: session.owner_process,
                started_at: session.started_at,
                ends_at: session.ends_at,
                keeps_display_on: session.keeps_display_on,
            })
            .collect();
        let awake_budget_is_spent = state
            .awake_period_started_at
            .and_then(|start| {
                self.effective_general_cap_seconds()
                    .map(|seconds| start.after_seconds(seconds))
            })
            .is_some_and(|cap_end| cap_end.continuous_ms <= at.continuous_ms);
        if awake_budget_is_spent {
            self.sessions.clear();
            self.grace_ends_at = None;
        }

        if self.sessions.is_empty() && self.grace_ends_at.is_none() {
            self.awake_period_started_at = None;
            self.battery_floor_warning_started_at = None;
            self.heat_warning_started_at = None;
            self.battery_temperature_since = None;
            self.battery_temperature_warning_started_at = None;
            return Vec::new();
        }

        self.awake_period_started_at = state.awake_period_started_at;
        self.battery_floor_warning_started_at = state.battery_floor_warning_started_at;
        self.heat_warning_started_at = state.heat_warning_started_at;
        self.battery_temperature_since = state.battery_temperature_since;
        self.battery_temperature_warning_started_at = state.battery_temperature_warning_started_at;

        if let Some((deadline, reason, detail)) = self.due_safety_stop(at) {
            let stopped_sessions = std::mem::take(&mut self.sessions);
            self.record_last_stop_with_detail(reason, detail.clone(), deadline);
            self.release_awake_period();
            return stopped_sessions
                .iter()
                .map(|session| EngineEffect::AppendLog {
                    entry: Self::stopped_log_entry(session, reason, Some(detail.clone()), deadline),
                })
                .collect();
        }

        let effect_id = self.take_next_effect_id();
        self.pending_idle_apply_effect_id = Some(effect_id);
        let mut effects = vec![EngineEffect::CreateIdleSleepAssertion {
            effect_id,
            assertion_name: "Phin: Keep awake".to_string(),
        }];
        effects.extend(self.update_safety_conditions(at));
        effects
    }

    pub fn snapshot(&self) -> EngineSnapshot {
        let stopping = self.stopping_snapshot();
        let lifecycle = if !self.sessions.is_empty() {
            if self.active_idle_assertion_id.is_none() {
                SessionLifecycleState::Starting
            } else if stopping.is_some() {
                SessionLifecycleState::Warning
            } else {
                SessionLifecycleState::Active
            }
        } else if self.grace_ends_at.is_some() {
            SessionLifecycleState::Grace
        } else {
            SessionLifecycleState::Idle
        };
        let session_state = if self.active_idle_assertion_id.is_none() {
            SessionState::Starting
        } else if stopping.is_some() {
            SessionState::Warning
        } else {
            SessionState::Active
        };
        let cap_end = self.cap_end_at();
        EngineSnapshot {
            lifecycle,
            sessions: self
                .sessions
                .iter()
                .map(|session| SessionSnapshot {
                    session_id: session.session_id.clone(),
                    owner: session.owner,
                    state: session_state,
                    started_at_continuous_ms: session.started_at.continuous_ms,
                    started_at_unix_ms: session.started_at.unix_ms,
                    ends_at_continuous_ms: session.ends_at.map(|end| end.continuous_ms),
                    ends_at_unix_ms: session.ends_at.map(|end| end.unix_ms),
                    keeps_display_on: session.keeps_display_on,
                })
                .collect(),
            lid_guidance: LidGuidance::KeepOpenNotSetUp,
            lid_closed: self.lid_closed,
            power_source: self.power_source,
            battery_percent: self.battery_percent,
            thermal_state: self.thermal_state,
            battery_temperature_hundredths_celsius: self.battery_temperature_hundredths_celsius,
            low_power_mode: self.low_power_mode,
            end_action: self.end_action,
            keep_screen_on: self.keep_screen_on,
            general_cap_seconds: self.general_cap_seconds,
            lid_open_battery_floor_percent: self.lid_open_battery_floor_percent,
            lid_open_heat_limit: self.lid_open_heat_limit,
            battery_temperature_limit_hundredths_celsius: self
                .battery_temperature_limit_hundredths_celsius,
            awake_period_started_at_continuous_ms: self
                .awake_period_started_at
                .map(|start| start.continuous_ms),
            cap_ends_at_continuous_ms: cap_end.map(|end| end.continuous_ms),
            cap_ends_at_unix_ms: cap_end.map(|end| end.unix_ms),
            grace_ends_at_continuous_ms: self.grace_ends_at.map(|end| end.continuous_ms),
            grace_ends_at_unix_ms: self.grace_ends_at.map(|end| end.unix_ms),
            stopping,
            last_stop: self.last_stop.clone(),
            start_blocker: self.start_blocker(),
            automatic_requests_paused: self.automatic_requests_paused,
            last_error: self.last_error.clone(),
        }
    }

    fn finish_last_session_natural_end(&mut self, at: EngineTime) -> Vec<EngineEffect> {
        self.record_last_stop(StopReason::Timer, at);
        if self.end_action == EndAction::SleepNow {
            return self.end_without_grace();
        }

        let mut effects = self.sync_display_assertion();
        if self.end_action == EndAction::LockScreen {
            effects.push(EngineEffect::LockScreen);
        }
        if self.active_idle_assertion_id.is_none() {
            effects.extend(self.release_awake_period());
            return effects;
        }

        let requested_grace_end = at.after_seconds(GRACE_SECONDS);
        let grace_end = self
            .cap_end_at()
            .filter(|cap_end| cap_end.continuous_ms < requested_grace_end.continuous_ms)
            .unwrap_or(requested_grace_end);
        if grace_end.continuous_ms <= at.continuous_ms {
            effects.extend(self.release_awake_period());
        } else {
            self.grace_ends_at = Some(grace_end);
        }
        effects
    }

    fn end_without_grace(&mut self) -> Vec<EngineEffect> {
        let mut effects = self.release_awake_period();
        match self.end_action {
            EndAction::SleepAsUsual => {}
            EndAction::LockScreen => effects.push(EngineEffect::LockScreen),
            EndAction::SleepNow => effects.push(EngineEffect::SleepNow),
        }
        effects
    }

    fn release_awake_period(&mut self) -> Vec<EngineEffect> {
        let mut effects = Vec::new();
        self.pending_display_apply_effect_id = None;
        if let Some(assertion_id) = self.active_display_assertion_id.take() {
            effects.push(EngineEffect::ReleaseDisplaySleepAssertion {
                effect_id: self.take_next_effect_id(),
                assertion_id,
            });
        }
        self.pending_idle_apply_effect_id = None;
        if let Some(assertion_id) = self.active_idle_assertion_id.take() {
            effects.push(EngineEffect::ReleaseIdleSleepAssertion {
                effect_id: self.take_next_effect_id(),
                assertion_id,
            });
        }
        self.awake_period_started_at = None;
        self.grace_ends_at = None;
        self.battery_floor_warning_started_at = None;
        self.heat_warning_started_at = None;
        self.battery_temperature_since = None;
        self.battery_temperature_warning_started_at = None;
        effects
    }

    fn sync_display_assertion(&mut self) -> Vec<EngineEffect> {
        if self.should_hold_display_assertion() {
            if self.active_display_assertion_id.is_none()
                && self.pending_display_apply_effect_id.is_none()
            {
                let effect_id = self.take_next_effect_id();
                self.pending_display_apply_effect_id = Some(effect_id);
                return vec![EngineEffect::CreateDisplaySleepAssertion {
                    effect_id,
                    assertion_name: "Phin: Keep the screen on".to_string(),
                }];
            }
            return Vec::new();
        }

        self.pending_display_apply_effect_id = None;
        if let Some(assertion_id) = self.active_display_assertion_id.take() {
            return vec![EngineEffect::ReleaseDisplaySleepAssertion {
                effect_id: self.take_next_effect_id(),
                assertion_id,
            }];
        }
        Vec::new()
    }

    fn should_hold_display_assertion(&self) -> bool {
        self.keep_screen_on
            && self.lid_closed == Some(false)
            && self
                .sessions
                .iter()
                .any(|session| session.owner == SessionOwner::User && session.keeps_display_on)
    }

    fn stopping_snapshot(&self) -> Option<StoppingSnapshot> {
        if self.awake_period_started_at.is_none() || self.active_idle_assertion_id.is_none() {
            return None;
        }

        let mut earliest: Option<(EngineTime, StopReason, String)> = None;
        if let Some(started_at) = self.battery_floor_warning_started_at {
            let deadline = started_at.after_seconds(SAFETY_WARNING_SECONDS);
            let detail = self.battery_floor_detail();
            earliest = Some((deadline, StopReason::BatteryFloor, detail));
        }
        if let Some(started_at) = self.heat_warning_started_at {
            let deadline = started_at.after_seconds(SAFETY_WARNING_SECONDS);
            let candidate = (deadline, StopReason::Heat, self.heat_detail());
            if earliest
                .as_ref()
                .is_none_or(|(current, _, _)| deadline.continuous_ms < current.continuous_ms)
            {
                earliest = Some(candidate);
            }
        }
        if let Some(started_at) = self.battery_temperature_warning_started_at {
            let deadline = started_at.after_seconds(SAFETY_WARNING_SECONDS);
            let candidate = (
                deadline,
                StopReason::BatteryTemp,
                self.battery_temperature_detail(),
            );
            if earliest
                .as_ref()
                .is_none_or(|(current, _, _)| deadline.continuous_ms < current.continuous_ms)
            {
                earliest = Some(candidate);
            }
        }
        if let Some(cap_end) = self.cap_end_at() {
            let candidate = (
                cap_end,
                StopReason::MaxTime,
                "the awake-time limit is near".to_string(),
            );
            if earliest
                .as_ref()
                .is_none_or(|(deadline, _, _)| cap_end.continuous_ms < deadline.continuous_ms)
            {
                earliest = Some(candidate);
            }
        }

        let (deadline, reason, detail) = earliest?;
        if deadline.continuous_ms <= self.last_time.continuous_ms {
            return None;
        }
        let remaining_ms = deadline.continuous_ms - self.last_time.continuous_ms;
        if remaining_ms > CAP_WARNING_SECONDS * 1_000 {
            return None;
        }
        Some(StoppingSnapshot {
            in_seconds: remaining_ms.div_ceil(1_000),
            reason,
            detail,
        })
    }

    fn start_blocker(&self) -> Option<StartBlockerSnapshot> {
        if self.battery_floor_active() {
            return Some(StartBlockerSnapshot {
                reason: StopReason::BatteryFloor,
                detail: self.battery_floor_detail(),
            });
        }
        if self.heat_active() {
            return Some(StartBlockerSnapshot {
                reason: StopReason::Heat,
                detail: self.heat_detail(),
            });
        }
        if self.battery_temperature_active() {
            return Some(StartBlockerSnapshot {
                reason: StopReason::BatteryTemp,
                detail: self.battery_temperature_detail(),
            });
        }
        None
    }

    fn fact_update_effects(&mut self, at: EngineTime) -> Vec<EngineEffect> {
        let mut effects = self.update_safety_conditions(at);
        effects.extend(self.tick(at));
        if self.awake_period_started_at.is_none() {
            effects.retain(|effect| !matches!(effect, EngineEffect::NotifySafetyStopComing { .. }));
        }
        effects
    }

    fn update_safety_conditions(&mut self, at: EngineTime) -> Vec<EngineEffect> {
        if self.awake_period_started_at.is_none() {
            self.battery_floor_warning_started_at = None;
            self.heat_warning_started_at = None;
            self.battery_temperature_since = None;
            self.battery_temperature_warning_started_at = None;
            return Vec::new();
        }

        let mut effects = Vec::new();
        if self.battery_floor_active() {
            if self.battery_floor_warning_started_at.is_none() {
                self.battery_floor_warning_started_at = Some(at);
                if let Some(effect) = self.safety_stop_coming_effect(StopReason::BatteryFloor, at) {
                    effects.push(effect);
                }
            }
        } else {
            self.battery_floor_warning_started_at = None;
        }

        if self.heat_active() {
            if self.heat_warning_started_at.is_none() {
                self.heat_warning_started_at = Some(at);
                if let Some(effect) = self.safety_stop_coming_effect(StopReason::Heat, at) {
                    effects.push(effect);
                }
            }
        } else {
            self.heat_warning_started_at = None;
        }

        if self.battery_temperature_active() {
            if self.battery_temperature_since.is_none() {
                self.battery_temperature_since = Some(at);
            }
            if let Some(since) = self.battery_temperature_since {
                let qualified_at = since.after_seconds(SAFETY_CONDITION_SECONDS);
                if at.continuous_ms >= qualified_at.continuous_ms
                    && self.battery_temperature_warning_started_at.is_none()
                {
                    self.battery_temperature_warning_started_at = Some(qualified_at);
                    if let Some(effect) =
                        self.safety_stop_coming_effect(StopReason::BatteryTemp, qualified_at)
                    {
                        effects.push(effect);
                    }
                }
            }
        } else {
            self.battery_temperature_since = None;
            self.battery_temperature_warning_started_at = None;
        }
        effects
    }

    fn safety_stop_coming_effect(
        &self,
        reason: StopReason,
        warning_started_at: EngineTime,
    ) -> Option<EngineEffect> {
        let safety_deadline = warning_started_at.after_seconds(SAFETY_WARNING_SECONDS);
        if self
            .cap_end_at()
            .is_some_and(|cap_end| cap_end.continuous_ms < safety_deadline.continuous_ms)
        {
            return None;
        }
        Some(EngineEffect::NotifySafetyStopComing {
            reason,
            in_seconds: SAFETY_WARNING_SECONDS,
        })
    }

    fn due_safety_stop(&self, at: EngineTime) -> Option<(EngineTime, StopReason, String)> {
        let mut due: Option<(EngineTime, StopReason, String)> = None;
        if let Some(started_at) = self.battery_floor_warning_started_at {
            let deadline = started_at.after_seconds(SAFETY_WARNING_SECONDS);
            if at.continuous_ms >= deadline.continuous_ms && self.battery_floor_active() {
                due = Some((
                    deadline,
                    StopReason::BatteryFloor,
                    self.battery_floor_detail(),
                ));
            }
        }
        if let Some(started_at) = self.heat_warning_started_at {
            let deadline = started_at.after_seconds(SAFETY_WARNING_SECONDS);
            if at.continuous_ms >= deadline.continuous_ms && self.heat_active() {
                let candidate = (deadline, StopReason::Heat, self.heat_detail());
                if due
                    .as_ref()
                    .is_none_or(|(current, _, _)| deadline.continuous_ms < current.continuous_ms)
                {
                    due = Some(candidate);
                }
            }
        }
        if let Some(started_at) = self.battery_temperature_warning_started_at {
            let deadline = started_at.after_seconds(SAFETY_WARNING_SECONDS);
            if at.continuous_ms >= deadline.continuous_ms && self.battery_temperature_active() {
                let candidate = (
                    deadline,
                    StopReason::BatteryTemp,
                    self.battery_temperature_detail(),
                );
                if due
                    .as_ref()
                    .is_none_or(|(current, _, _)| deadline.continuous_ms < current.continuous_ms)
                {
                    due = Some(candidate);
                }
            }
        }
        due
    }

    fn battery_floor_active(&self) -> bool {
        self.power_source == PowerSource::Battery
            && self
                .battery_percent
                .is_some_and(|percent| percent <= self.lid_open_battery_floor_percent)
    }

    fn battery_temperature_active(&self) -> bool {
        self.battery_temperature_hundredths_celsius
            .is_some_and(|temperature| {
                temperature > self.battery_temperature_limit_hundredths_celsius
            })
    }

    fn battery_temperature_detail(&self) -> String {
        format!(
            "battery temperature above {} °C for 3 minutes",
            self.battery_temperature_limit_hundredths_celsius as f64 / 100.0
        )
    }

    fn heat_active(&self) -> bool {
        self.thermal_state
            .is_some_and(|state| state >= self.lid_open_heat_limit)
    }

    fn heat_detail(&self) -> String {
        let word = match self.lid_open_heat_limit {
            ThermalState::Nominal => "cool",
            ThermalState::Fair => "warm",
            ThermalState::Serious => "hot",
            ThermalState::Critical => "very hot",
        };
        format!("{word} for 1 minute")
    }

    fn battery_floor_detail(&self) -> String {
        format!(
            "battery at {}%, your limit",
            self.lid_open_battery_floor_percent
        )
    }

    fn cap_end_at(&self) -> Option<EngineTime> {
        let start = self.awake_period_started_at?;
        let seconds = self.effective_general_cap_seconds()?;
        Some(start.after_seconds(seconds))
    }

    fn effective_general_cap_seconds(&self) -> Option<u64> {
        match self.general_cap_seconds {
            Some(seconds) => Some(seconds),
            None if self.power_source == PowerSource::PowerAdapter => None,
            None => Some(DEFAULT_GENERAL_CAP_SECONDS),
        }
    }

    fn clamp_to_cap(&self, requested: EngineTime) -> EngineTime {
        match self.cap_end_at() {
            Some(cap_end) if cap_end.continuous_ms < requested.continuous_ms => cap_end,
            _ => requested,
        }
    }

    fn started_log_entry(
        session_id: String,
        owner: SessionOwner,
        ends_at: Option<EngineTime>,
        at: EngineTime,
    ) -> LogEntry {
        LogEntry {
            at_unix_ms: at.unix_ms,
            kind: LogEventKind::SessionStarted,
            session_id,
            owner,
            reason: None,
            detail: None,
            ends_at_unix_ms: ends_at.map(|end| end.unix_ms),
        }
    }

    fn stopped_log_entry(
        session: &Session,
        reason: StopReason,
        detail: Option<String>,
        at: EngineTime,
    ) -> LogEntry {
        LogEntry {
            at_unix_ms: at.unix_ms,
            kind: LogEventKind::SessionStopped,
            session_id: session.session_id.clone(),
            owner: session.owner,
            reason: Some(reason),
            detail: detail.or_else(|| Some(reason.detail().to_string())),
            ends_at_unix_ms: session.ends_at.map(|end| end.unix_ms),
        }
    }

    fn record_last_stop(&mut self, reason: StopReason, at: EngineTime) {
        self.record_last_stop_with_detail(reason, reason.detail().to_string(), at);
    }

    fn record_last_stop_with_detail(&mut self, reason: StopReason, detail: String, at: EngineTime) {
        self.last_stop = Some(LastStopSnapshot {
            at_unix_ms: at.unix_ms,
            reason,
            detail,
        });
    }

    fn take_next_effect_id(&mut self) -> u64 {
        let effect_id = self.next_effect_id;
        self.next_effect_id += 1;
        effect_id
    }
}

impl Default for PhinEngine {
    fn default() -> Self {
        Self::new()
    }
}

pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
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

    fn apply_idle_assertion(engine: &mut PhinEngine, effects: &[EngineEffect], at: EngineTime) {
        let EngineEffect::CreateIdleSleepAssertion { effect_id, .. } = effects[0] else {
            panic!("expected an idle assertion creation effect");
        };
        engine.idle_assertion_applied(effect_id, 42, at);
    }

    #[test]
    fn an_until_deadline_crossing_midnight_keeps_the_matching_continuous_deadline() {
        let mut engine = PhinEngine::new();
        let start = at(1_000, 1_797_291_000_000);
        let target_unix_ms = 1_797_296_400_000;

        engine.start_user_session_until(target_unix_ms, start);

        let session = &engine.snapshot().sessions[0];
        assert_eq!(session.ends_at_unix_ms, Some(target_unix_ms));
        assert_eq!(session.ends_at_continuous_ms, Some(5_401_000));
    }

    #[test]
    fn stale_power_effect_results_are_released_after_a_stop() {
        let mut engine = PhinEngine::new();
        let start = at(1_000, 1_796_516_640_000);
        let idle_effects = engine.start_user_session(Some(3_600), start);
        let EngineEffect::CreateIdleSleepAssertion {
            effect_id: idle_effect_id,
            ..
        } = idle_effects[0]
        else {
            panic!("expected an idle assertion creation effect");
        };
        let display_effects = engine.lid_state_changed(false, at(1_100, 1_796_516_640_100));
        let EngineEffect::CreateDisplaySleepAssertion {
            effect_id: display_effect_id,
            ..
        } = display_effects[0]
        else {
            panic!("expected a display assertion creation effect");
        };

        engine.stop_all_sessions(at(2_000, 1_796_516_641_000));
        let idle_result =
            engine.idle_assertion_applied(idle_effect_id, 42, at(2_100, 1_796_516_641_100));
        let display_result =
            engine.display_assertion_applied(display_effect_id, 77, at(2_200, 1_796_516_641_200));

        assert!(matches!(
            idle_result.first(),
            Some(EngineEffect::ReleaseIdleSleepAssertion {
                assertion_id: 42,
                ..
            })
        ));
        assert!(matches!(
            display_result.first(),
            Some(EngineEffect::ReleaseDisplaySleepAssertion {
                assertion_id: 77,
                ..
            })
        ));
        assert_eq!(engine.snapshot().lifecycle, SessionLifecycleState::Idle);
    }

    #[test]
    fn an_idle_assertion_failure_does_not_claim_an_active_session() {
        let mut engine = PhinEngine::new();
        let start = at(1_000, 1_796_516_640_000);
        let effects = engine.start_user_session(Some(3_600), start);
        let EngineEffect::CreateIdleSleepAssertion { effect_id, .. } = effects[0] else {
            panic!("expected an idle assertion creation effect");
        };

        engine.idle_assertion_failed(
            effect_id,
            "injected assertion failure".to_string(),
            at(1_100, 1_796_516_640_100),
        );

        assert_eq!(engine.snapshot().lifecycle, SessionLifecycleState::Idle);
        assert!(engine.snapshot().sessions.is_empty());
        assert_eq!(
            engine.snapshot().last_error.as_deref(),
            Some("injected assertion failure")
        );
    }

    #[test]
    fn plugging_in_clears_a_no_limit_battery_cap_warning() {
        let mut engine = PhinEngine::new();
        engine.set_general_cap(None, at(0, 1_796_516_640_000));
        engine.power_source_changed(PowerSource::Battery, at(0, 1_796_516_640_000));
        let start = at(1_000, 1_796_516_641_000);
        let effects = engine.start_user_session(None, start);
        apply_idle_assertion(&mut engine, &effects, at(1_100, 1_796_516_641_100));

        engine.tick(at(43_141_000, 1_796_559_781_000));
        assert_eq!(engine.snapshot().lifecycle, SessionLifecycleState::Warning);

        engine.power_source_changed(PowerSource::PowerAdapter, at(43_142_000, 1_796_559_782_000));

        assert_eq!(engine.snapshot().cap_ends_at_continuous_ms, None);
        assert_eq!(engine.snapshot().stopping, None);
        assert_eq!(engine.snapshot().lifecycle, SessionLifecycleState::Active);
    }

    #[test]
    fn grace_is_included_in_the_awake_period_cap() {
        let mut engine = PhinEngine::new();
        engine.set_general_cap(Some(120), at(0, 1_796_516_640_000));
        let start = at(1_000, 1_796_516_641_000);
        let effects = engine.start_user_session(Some(60), start);
        apply_idle_assertion(&mut engine, &effects, at(1_100, 1_796_516_641_100));

        engine.tick(at(61_000, 1_796_516_701_000));

        assert_eq!(engine.snapshot().lifecycle, SessionLifecycleState::Grace);
        assert_eq!(engine.snapshot().grace_ends_at_continuous_ms, Some(121_000));

        let effects = engine.tick(at(121_000, 1_796_516_761_000));
        assert!(matches!(
            effects.last(),
            Some(EngineEffect::ReleaseIdleSleepAssertion {
                assertion_id: 42,
                ..
            })
        ));
        assert_eq!(
            engine.snapshot().last_stop.as_ref().map(|stop| stop.reason),
            Some(StopReason::MaxTime)
        );
    }

    #[test]
    fn starting_during_grace_continues_the_same_awake_period_and_cap() {
        let mut engine = PhinEngine::new();
        engine.set_general_cap(Some(3_600), at(0, 1_796_516_640_000));
        let start = at(1_000, 1_796_516_641_000);
        let effects = engine.start_user_session(Some(60), start);
        apply_idle_assertion(&mut engine, &effects, at(1_100, 1_796_516_641_100));
        engine.tick(at(61_000, 1_796_516_701_000));
        assert_eq!(engine.snapshot().lifecycle, SessionLifecycleState::Grace);

        let restart_effects = engine.start_user_session(Some(60), at(90_000, 1_796_516_730_000));

        assert!(
            !restart_effects
                .iter()
                .any(|effect| matches!(effect, EngineEffect::CreateIdleSleepAssertion { .. }))
        );
        assert_eq!(engine.snapshot().lifecycle, SessionLifecycleState::Active);
        assert_eq!(engine.snapshot().grace_ends_at_continuous_ms, None);
        assert_eq!(
            engine.snapshot().awake_period_started_at_continuous_ms,
            Some(1_000)
        );
        assert_eq!(engine.snapshot().cap_ends_at_continuous_ms, Some(3_601_000));
    }

    #[test]
    fn user_sessions_hold_a_display_assertion_only_while_the_lid_is_open() {
        let mut engine = PhinEngine::new();
        let start = at(1_000, 1_796_516_640_000);
        let idle_effects = engine.start_user_session(Some(60), start);
        assert!(
            !idle_effects
                .iter()
                .any(|effect| matches!(effect, EngineEffect::CreateDisplaySleepAssertion { .. })),
            "an unknown lid state must not keep the display awake"
        );
        apply_idle_assertion(&mut engine, &idle_effects, at(1_100, 1_796_516_640_100));

        let lid_open_effects = engine.lid_state_changed(false, at(1_200, 1_796_516_640_200));
        let Some(EngineEffect::CreateDisplaySleepAssertion { effect_id, .. }) =
            lid_open_effects.first()
        else {
            panic!("expected a display assertion when the lid opens");
        };
        engine.display_assertion_applied(*effect_id, 77, at(1_300, 1_796_516_640_300));

        let lid_closed_effects = engine.lid_state_changed(true, at(2_000, 1_796_516_641_000));
        assert!(matches!(
            lid_closed_effects.first(),
            Some(EngineEffect::ReleaseDisplaySleepAssertion {
                assertion_id: 77,
                ..
            })
        ));

        let reopened_effects = engine.lid_state_changed(false, at(3_000, 1_796_516_642_000));
        let Some(EngineEffect::CreateDisplaySleepAssertion { effect_id, .. }) =
            reopened_effects.first()
        else {
            panic!("expected the display assertion to return when the lid reopens");
        };
        engine.display_assertion_applied(*effect_id, 78, at(3_100, 1_796_516_642_100));

        let expiry_effects = engine.tick(at(61_000, 1_796_516_700_000));
        assert!(expiry_effects.iter().any(|effect| matches!(
            effect,
            EngineEffect::ReleaseDisplaySleepAssertion {
                assertion_id: 78,
                ..
            }
        )));
        assert!(
            !expiry_effects
                .iter()
                .any(|effect| matches!(effect, EngineEffect::ReleaseIdleSleepAssertion { .. })),
            "the idle assertion remains held through grace"
        );
    }

    #[test]
    fn keep_screen_off_never_creates_a_display_assertion() {
        let mut engine = PhinEngine::new();
        engine.set_keep_screen_on(false, at(0, 1_796_516_640_000));
        let start = at(1_000, 1_796_516_641_000);
        let effects = engine.start_user_session(Some(60), start);
        apply_idle_assertion(&mut engine, &effects, at(1_100, 1_796_516_641_100));

        let lid_open_effects = engine.lid_state_changed(false, at(1_200, 1_796_516_641_200));

        assert!(
            !lid_open_effects
                .iter()
                .any(|effect| matches!(effect, EngineEffect::CreateDisplaySleepAssertion { .. }))
        );
    }

    #[test]
    fn deadlines_follow_the_continuous_clock_across_a_sleep_time_jump() {
        let mut engine = PhinEngine::new();
        let start = at(1_000, 1_796_516_640_000);
        let effects = engine.start_user_session(Some(3_600), start);
        apply_idle_assertion(&mut engine, &effects, at(1_100, 1_796_516_640_100));

        let before_end = engine.tick(at(1_800_999, 1_796_516_940_000));
        assert!(before_end.is_empty());
        assert_eq!(engine.snapshot().sessions.len(), 1);

        let after_jump = engine.tick(at(3_601_000, 1_796_516_940_001));
        assert_eq!(engine.snapshot().lifecycle, SessionLifecycleState::Grace);
        assert!(
            !after_jump
                .iter()
                .any(|effect| matches!(effect, EngineEffect::ReleaseIdleSleepAssertion { .. }))
        );
    }

    #[test]
    fn a_cap_stop_skips_grace_but_still_runs_the_end_action() {
        let mut engine = PhinEngine::new();
        engine.set_end_action(EndAction::LockScreen);
        engine.set_general_cap(Some(60), at(0, 1_796_516_640_000));
        let start = at(1_000, 1_796_516_641_000);
        let effects = engine.start_user_session(Some(120), start);
        apply_idle_assertion(&mut engine, &effects, at(1_100, 1_796_516_641_100));

        let cap_effects = engine.tick(at(61_000, 1_796_516_701_000));

        let release_index = cap_effects
            .iter()
            .position(|effect| {
                matches!(
                    effect,
                    EngineEffect::ReleaseIdleSleepAssertion {
                        assertion_id: 42,
                        ..
                    }
                )
            })
            .expect("expected the idle assertion release");
        let lock_index = cap_effects
            .iter()
            .position(|effect| matches!(effect, EngineEffect::LockScreen))
            .expect("expected the lock-screen end action");
        assert!(release_index < lock_index);
        assert_eq!(engine.snapshot().lifecycle, SessionLifecycleState::Idle);
        assert_eq!(engine.snapshot().grace_ends_at_continuous_ms, None);
    }

    #[test]
    fn a_sixty_second_warning_precedes_the_cap_and_the_cap_stops_without_grace() {
        let mut engine = PhinEngine::new();
        engine.set_general_cap(Some(3_600), at(0, 1_796_516_640_000));
        let start = at(1_000, 1_796_516_641_000);
        let effects = engine.start_user_session(Some(7_200), start);
        apply_idle_assertion(&mut engine, &effects, at(1_100, 1_796_516_641_100));

        engine.tick(at(3_540_000, 1_796_520_180_000));
        assert_eq!(engine.snapshot().stopping, None);

        engine.tick(at(3_541_000, 1_796_520_181_000));
        let stopping = engine.snapshot().stopping.expect("expected a cap warning");
        assert_eq!(stopping.in_seconds, 60);
        assert_eq!(stopping.reason, StopReason::MaxTime);
        assert_eq!(stopping.detail, "the awake-time limit is near");
        assert_eq!(engine.snapshot().lifecycle, SessionLifecycleState::Warning);
        assert_eq!(engine.snapshot().sessions[0].state, SessionState::Warning);

        engine.tick(at(3_600_999, 1_796_520_240_999));
        assert_eq!(
            engine.snapshot().stopping.map(|stop| stop.in_seconds),
            Some(1)
        );

        let cap_effects = engine.tick(at(3_601_000, 1_796_520_241_000));
        assert!(matches!(
            cap_effects.last(),
            Some(EngineEffect::ReleaseIdleSleepAssertion {
                assertion_id: 42,
                ..
            })
        ));
        assert_eq!(engine.snapshot().lifecycle, SessionLifecycleState::Idle);
        assert_eq!(engine.snapshot().grace_ends_at_continuous_ms, None);
        assert_eq!(
            engine.snapshot().last_stop.as_ref().map(|stop| stop.reason),
            Some(StopReason::MaxTime)
        );
    }

    #[test]
    fn no_limit_is_available_on_power_but_battery_uses_the_twelve_hour_default() {
        let mut engine = PhinEngine::new();
        let start = at(1_000, 1_796_516_640_000);
        engine.set_general_cap(None, start);
        engine.power_source_changed(PowerSource::PowerAdapter, at(1_100, 1_796_516_640_100));
        engine.start_user_session(None, at(2_000, 1_796_516_641_000));

        assert_eq!(engine.snapshot().cap_ends_at_continuous_ms, None);

        engine.power_source_changed(PowerSource::Battery, at(3_000, 1_796_516_642_000));

        assert_eq!(
            engine.snapshot().cap_ends_at_continuous_ms,
            Some(43_202_000)
        );
    }

    #[test]
    fn plus_thirty_extends_a_timed_user_session() {
        let mut engine = PhinEngine::new();
        let start = at(1_000, 1_796_516_640_000);
        engine.start_user_session(Some(1_800), start);

        engine.extend_user_session(1_800, at(600_000, 1_796_517_239_000));

        let session = &engine.snapshot().sessions[0];
        assert_eq!(session.ends_at_continuous_ms, Some(3_601_000));
        assert_eq!(session.ends_at_unix_ms, Some(1_796_520_240_000));
    }

    #[test]
    fn plus_thirty_does_not_add_a_timer_to_an_untimed_session() {
        let mut engine = PhinEngine::new();
        let start = at(1_000, 1_796_516_640_000);
        engine.start_user_session(None, start);

        engine.extend_user_session(1_800, at(600_000, 1_796_517_239_000));

        let session = &engine.snapshot().sessions[0];
        assert_eq!(session.ends_at_continuous_ms, None);
        assert_eq!(session.ends_at_unix_ms, None);
    }

    #[test]
    fn plus_thirty_and_refresh_are_clamped_at_the_awake_period_cap() {
        let mut engine = PhinEngine::new();
        engine.set_general_cap(Some(3_600), at(0, 1_796_516_640_000));
        let start = at(1_000, 1_796_516_641_000);
        let effects = engine.start_user_session(Some(1_800), start);
        apply_idle_assertion(&mut engine, &effects, at(1_100, 1_796_516_641_100));

        engine.extend_user_session(1_800, at(600_000, 1_796_517_240_000));

        let session = &engine.snapshot().sessions[0];
        assert_eq!(session.ends_at_continuous_ms, Some(3_601_000));
        assert_eq!(session.ends_at_unix_ms, Some(1_796_520_241_000));

        engine.refresh_user_session(7_200, at(1_200_000, 1_796_517_840_000));

        let session = &engine.snapshot().sessions[0];
        assert_eq!(session.ends_at_continuous_ms, Some(3_601_000));
        assert_eq!(session.ends_at_unix_ms, Some(1_796_520_241_000));
    }

    #[test]
    fn the_general_cap_defaults_to_twelve_hours() {
        let mut engine = PhinEngine::new();
        let start = at(1_000, 1_796_516_640_000);
        engine.start_user_session(Some(3_600), start);

        assert_eq!(
            engine.snapshot().cap_ends_at_continuous_ms,
            Some(43_201_000)
        );
        assert_eq!(
            engine.snapshot().cap_ends_at_unix_ms,
            Some(1_796_559_840_000)
        );
    }

    #[test]
    fn lock_screen_runs_at_natural_expiry_while_grace_keeps_the_mac_awake() {
        let mut engine = PhinEngine::new();
        engine.set_end_action(EndAction::LockScreen);
        let start = at(1_000, 1_796_516_640_000);
        let effects = engine.start_user_session(Some(3_600), start);
        apply_idle_assertion(&mut engine, &effects, at(1_100, 1_796_516_640_100));

        let expiry_effects = engine.tick(at(3_601_000, 1_796_520_240_000));

        assert!(
            expiry_effects
                .iter()
                .any(|effect| matches!(effect, EngineEffect::LockScreen))
        );
        assert!(
            !expiry_effects
                .iter()
                .any(|effect| matches!(effect, EngineEffect::ReleaseIdleSleepAssertion { .. }))
        );
        assert_eq!(engine.snapshot().lifecycle, SessionLifecycleState::Grace);

        let grace_end_effects = engine.tick(at(3_781_000, 1_796_520_420_000));
        assert_eq!(
            grace_end_effects
                .iter()
                .filter(|effect| matches!(effect, EngineEffect::LockScreen))
                .count(),
            0
        );
    }

    #[test]
    fn sleep_now_skips_grace_and_runs_after_releasing_the_power_effect() {
        let mut engine = PhinEngine::new();
        engine.set_end_action(EndAction::SleepNow);
        let start = at(1_000, 1_796_516_640_000);
        let effects = engine.start_user_session(Some(3_600), start);
        apply_idle_assertion(&mut engine, &effects, at(1_100, 1_796_516_640_100));

        let expiry_effects = engine.tick(at(3_601_000, 1_796_520_240_000));

        let release_index = expiry_effects
            .iter()
            .position(|effect| {
                matches!(
                    effect,
                    EngineEffect::ReleaseIdleSleepAssertion {
                        assertion_id: 42,
                        ..
                    }
                )
            })
            .expect("expected the idle assertion release");
        let sleep_index = expiry_effects
            .iter()
            .position(|effect| matches!(effect, EngineEffect::SleepNow))
            .expect("expected a sleep-now effect");
        assert!(release_index < sleep_index);
        assert_eq!(engine.snapshot().lifecycle, SessionLifecycleState::Idle);
        assert_eq!(engine.snapshot().grace_ends_at_continuous_ms, None);
    }

    #[test]
    fn clicked_stops_skip_grace_and_end_actions() {
        let mut engine = PhinEngine::new();
        engine.set_end_action(EndAction::LockScreen);
        let start = at(1_000, 1_796_516_640_000);
        let effects = engine.start_user_session(Some(3_600), start);
        apply_idle_assertion(&mut engine, &effects, at(1_100, 1_796_516_640_100));

        let stop_effects = engine.stop_all_sessions(at(2_000, 1_796_516_641_000));

        assert!(stop_effects.iter().any(|effect| matches!(
            effect,
            EngineEffect::ReleaseIdleSleepAssertion {
                assertion_id: 42,
                ..
            }
        )));
        assert!(
            !stop_effects
                .iter()
                .any(|effect| matches!(effect, EngineEffect::LockScreen | EngineEffect::SleepNow))
        );
        assert_eq!(engine.snapshot().lifecycle, SessionLifecycleState::Idle);
        assert_eq!(engine.snapshot().grace_ends_at_continuous_ms, None);
        assert_eq!(
            engine.snapshot().last_stop.as_ref().map(|stop| stop.reason),
            Some(StopReason::UserStop)
        );
    }

    #[test]
    fn natural_expiry_holds_the_confirmed_power_effect_for_three_minutes_of_grace() {
        let mut engine = PhinEngine::new();
        let start = at(1_000, 1_796_516_640_000);
        let effects = engine.start_user_session(Some(3_600), start);
        apply_idle_assertion(&mut engine, &effects, at(1_100, 1_796_516_640_100));

        let expiry_effects = engine.tick(at(3_601_000, 1_796_520_240_000));

        assert_eq!(engine.snapshot().lifecycle, SessionLifecycleState::Grace);
        assert!(
            !expiry_effects
                .iter()
                .any(|effect| matches!(effect, EngineEffect::ReleaseIdleSleepAssertion { .. }))
        );
        assert_eq!(
            engine.snapshot().grace_ends_at_continuous_ms,
            Some(3_781_000)
        );
        assert_eq!(
            engine.snapshot().last_stop.as_ref().map(|stop| stop.reason),
            Some(StopReason::Timer)
        );

        let before_grace_end = engine.tick(at(3_780_999, 1_796_520_419_999));
        assert!(
            !before_grace_end
                .iter()
                .any(|effect| matches!(effect, EngineEffect::ReleaseIdleSleepAssertion { .. }))
        );

        let grace_end_effects = engine.tick(at(3_781_000, 1_796_520_420_000));
        assert!(matches!(
            grace_end_effects.last(),
            Some(EngineEffect::ReleaseIdleSleepAssertion {
                assertion_id: 42,
                ..
            })
        ));
        assert_eq!(engine.snapshot().lifecycle, SessionLifecycleState::Idle);
    }

    #[test]
    fn overlapping_sessions_share_one_awake_period_and_assertion() {
        let mut engine = PhinEngine::new();
        let start = at(1_000, 1_796_516_640_000);

        let first_effects = engine.start_user_session(Some(1_800), start);
        assert_eq!(
            first_effects
                .iter()
                .filter(|effect| matches!(effect, EngineEffect::CreateIdleSleepAssertion { .. }))
                .count(),
            1
        );
        apply_idle_assertion(&mut engine, &first_effects, at(1_100, 1_796_516_640_100));

        let second_effects = engine.start_user_session(Some(3_600), at(10_000, 1_796_516_649_000));
        assert!(
            !second_effects
                .iter()
                .any(|effect| matches!(effect, EngineEffect::CreateIdleSleepAssertion { .. })),
            "the overlapping session must reuse the existing power effect"
        );
        assert_eq!(engine.snapshot().sessions.len(), 2);

        let first_expiry = engine.tick(at(1_801_000, 1_796_518_440_000));
        assert!(
            !first_expiry
                .iter()
                .any(|effect| matches!(effect, EngineEffect::ReleaseIdleSleepAssertion { .. }))
        );
        assert_eq!(engine.snapshot().sessions.len(), 1);
        assert_eq!(engine.snapshot().lifecycle, SessionLifecycleState::Active);

        let last_expiry = engine.tick(at(3_610_000, 1_796_520_249_000));
        assert!(
            !last_expiry
                .iter()
                .any(|effect| matches!(effect, EngineEffect::ReleaseIdleSleepAssertion { .. })),
            "natural expiry enters grace before releasing the idle assertion"
        );
        assert_eq!(engine.snapshot().lifecycle, SessionLifecycleState::Grace);
    }

    #[test]
    fn untimed_user_sessions_have_no_own_deadline_and_do_not_expire() {
        let mut engine = PhinEngine::new();
        let started = at(1_000, 1_796_516_640_000);

        let effects = engine.start_user_session(None, started);

        assert!(matches!(
            effects.first(),
            Some(EngineEffect::CreateIdleSleepAssertion { .. })
        ));
        let session = &engine.snapshot().sessions[0];
        assert_eq!(session.ends_at_continuous_ms, None);
        assert_eq!(session.ends_at_unix_ms, None);

        apply_idle_assertion(&mut engine, &effects, at(1_100, 1_796_516_640_100));
        let effects = engine.tick(at(3_601_000, 1_796_520_240_000));

        assert!(effects.is_empty());
        assert_eq!(engine.snapshot().sessions.len(), 1);
        assert_eq!(engine.snapshot().lifecycle, SessionLifecycleState::Active);
    }

    #[test]
    fn low_battery_warns_then_stops_without_grace() {
        let mut engine = PhinEngine::new();
        engine.power_facts_changed(PowerSource::Battery, Some(75), at(0, 1_796_516_640_000));
        let start = at(1_000, 1_796_516_641_000);
        let effects = engine.start_user_session(Some(3_600), start);
        apply_idle_assertion(&mut engine, &effects, at(1_100, 1_796_516_641_100));

        let warning_effects = engine.power_facts_changed(
            PowerSource::Battery,
            Some(20),
            at(10_000, 1_796_516_650_000),
        );

        assert!(matches!(
            warning_effects.first(),
            Some(EngineEffect::NotifySafetyStopComing {
                reason: StopReason::BatteryFloor,
                in_seconds: 60,
            })
        ));
        let stopping = engine
            .snapshot()
            .stopping
            .expect("expected a battery warning");
        assert_eq!(stopping.reason, StopReason::BatteryFloor);
        assert_eq!(stopping.in_seconds, 60);
        assert_eq!(stopping.detail, "battery at 20%, your limit");

        engine.tick(at(69_999, 1_796_516_709_999));
        assert_eq!(engine.snapshot().lifecycle, SessionLifecycleState::Warning);
        assert_eq!(
            engine.snapshot().stopping.map(|stop| stop.in_seconds),
            Some(1)
        );

        let stop_effects = engine.tick(at(70_000, 1_796_516_710_000));

        assert!(stop_effects.iter().any(|effect| matches!(
            effect,
            EngineEffect::ReleaseIdleSleepAssertion {
                assertion_id: 42,
                ..
            }
        )));
        assert!(matches!(
            stop_effects.last(),
            Some(EngineEffect::NotifySafetyStopped {
                reason: StopReason::BatteryFloor,
            })
        ));
        assert_eq!(engine.snapshot().lifecycle, SessionLifecycleState::Idle);
        assert_eq!(engine.snapshot().grace_ends_at_continuous_ms, None);
        let last_stop = engine.snapshot().last_stop.expect("expected a last stop");
        assert_eq!(last_stop.reason, StopReason::BatteryFloor);
        assert_eq!(last_stop.detail, "battery at 20%, your limit");
    }

    #[test]
    fn a_cap_stop_suppresses_a_safety_warning_that_arrives_at_the_same_time() {
        let mut engine = PhinEngine::new();
        engine.set_general_cap(Some(60), at(0, 1_796_516_640_000));
        engine.power_facts_changed(PowerSource::Battery, Some(75), at(0, 1_796_516_640_000));
        let start = at(1_000, 1_796_516_641_000);
        let effects = engine.start_user_session(Some(3_600), start);
        apply_idle_assertion(&mut engine, &effects, at(1_100, 1_796_516_641_100));

        let stop_effects = engine.power_facts_changed(
            PowerSource::Battery,
            Some(20),
            at(61_000, 1_796_516_701_000),
        );

        assert!(
            !stop_effects
                .iter()
                .any(|effect| matches!(effect, EngineEffect::NotifySafetyStopComing { .. })),
            "unexpected warning effects: {stop_effects:?}"
        );
        assert_eq!(
            engine.snapshot().last_stop.map(|stop| stop.reason),
            Some(StopReason::MaxTime)
        );
    }

    #[test]
    fn a_closer_cap_suppresses_a_new_safety_warning_notification() {
        let mut engine = PhinEngine::new();
        engine.set_general_cap(Some(90), at(0, 1_796_516_640_000));
        engine.power_facts_changed(PowerSource::Battery, Some(75), at(0, 1_796_516_640_000));
        let start = at(1_000, 1_796_516_641_000);
        let effects = engine.start_user_session(Some(3_600), start);
        apply_idle_assertion(&mut engine, &effects, at(1_100, 1_796_516_641_100));

        let warning_effects = engine.power_facts_changed(
            PowerSource::Battery,
            Some(20),
            at(40_000, 1_796_516_680_000),
        );

        assert!(
            !warning_effects
                .iter()
                .any(|effect| matches!(effect, EngineEffect::NotifySafetyStopComing { .. })),
            "the closer cap should suppress the later safety notification: {warning_effects:?}"
        );
        assert_eq!(
            engine.snapshot().stopping.map(|stopping| stopping.reason),
            Some(StopReason::MaxTime)
        );
    }

    #[test]
    fn a_safety_stop_notification_is_issued_before_the_end_action() {
        let mut engine = PhinEngine::new();
        engine.set_end_action(EndAction::SleepNow);
        engine.power_facts_changed(PowerSource::Battery, Some(75), at(0, 1_796_516_640_000));
        let start = at(1_000, 1_796_516_641_000);
        let effects = engine.start_user_session(Some(3_600), start);
        apply_idle_assertion(&mut engine, &effects, at(1_100, 1_796_516_641_100));
        engine.power_facts_changed(
            PowerSource::Battery,
            Some(20),
            at(10_000, 1_796_516_650_000),
        );

        let stop_effects = engine.tick(at(70_000, 1_796_516_710_000));

        let notification_index = stop_effects
            .iter()
            .position(|effect| {
                matches!(
                    effect,
                    EngineEffect::NotifySafetyStopped {
                        reason: StopReason::BatteryFloor,
                    }
                )
            })
            .expect("expected a safety-stop notification");
        let sleep_index = stop_effects
            .iter()
            .position(|effect| matches!(effect, EngineEffect::SleepNow))
            .expect("expected the sleep-now end action");
        assert!(notification_index < sleep_index);
    }

    #[test]
    fn a_low_battery_warning_ends_when_power_or_charge_recovers() {
        let mut engine = PhinEngine::new();
        engine.power_facts_changed(PowerSource::Battery, Some(75), at(0, 1_796_516_640_000));
        let start = at(1_000, 1_796_516_641_000);
        let effects = engine.start_user_session(Some(3_600), start);
        apply_idle_assertion(&mut engine, &effects, at(1_100, 1_796_516_641_100));
        engine.power_facts_changed(
            PowerSource::Battery,
            Some(20),
            at(10_000, 1_796_516_650_000),
        );
        assert_eq!(
            engine.snapshot().stopping.map(|stop| stop.reason),
            Some(StopReason::BatteryFloor)
        );

        engine.power_facts_changed(
            PowerSource::PowerAdapter,
            Some(20),
            at(20_000, 1_796_516_660_000),
        );

        assert_eq!(engine.snapshot().stopping, None);
        assert_eq!(engine.snapshot().lifecycle, SessionLifecycleState::Active);

        engine.power_facts_changed(
            PowerSource::Battery,
            Some(20),
            at(30_000, 1_796_516_670_000),
        );
        assert_eq!(
            engine.snapshot().stopping.map(|stop| stop.in_seconds),
            Some(60)
        );

        engine.power_facts_changed(
            PowerSource::Battery,
            Some(21),
            at(40_000, 1_796_516_680_000),
        );

        assert_eq!(engine.snapshot().stopping, None);
        assert_eq!(engine.snapshot().lifecycle, SessionLifecycleState::Active);
        engine.tick(at(91_000, 1_796_516_731_000));
        assert_eq!(engine.snapshot().lifecycle, SessionLifecycleState::Active);
    }

    #[test]
    fn starting_is_refused_with_the_reason_when_the_battery_floor_already_applies() {
        let mut engine = PhinEngine::new();
        engine.power_facts_changed(PowerSource::Battery, Some(20), at(0, 1_796_516_640_000));

        let effects = engine.start_user_session(Some(3_600), at(1_000, 1_796_516_641_000));

        assert!(effects.is_empty());
        assert!(engine.snapshot().sessions.is_empty());
        assert_eq!(engine.snapshot().lifecycle, SessionLifecycleState::Idle);
        let blocker = engine
            .snapshot()
            .start_blocker
            .expect("expected a start blocker");
        assert_eq!(blocker.reason, StopReason::BatteryFloor);
        assert_eq!(blocker.detail, "battery at 20%, your limit");
    }

    #[test]
    fn heat_warns_right_away_without_the_helper_then_stops_if_it_persists() {
        let mut engine = PhinEngine::new();
        engine.thermal_state_changed(ThermalState::Nominal, at(0, 1_796_516_640_000));
        let start = at(1_000, 1_796_516_641_000);
        let effects = engine.start_user_session(Some(3_600), start);
        apply_idle_assertion(&mut engine, &effects, at(1_100, 1_796_516_641_100));

        let warning_effects =
            engine.thermal_state_changed(ThermalState::Serious, at(10_000, 1_796_516_650_000));

        assert!(matches!(
            warning_effects.first(),
            Some(EngineEffect::NotifySafetyStopComing {
                reason: StopReason::Heat,
                in_seconds: 60,
            })
        ));
        let stopping = engine.snapshot().stopping.expect("expected a heat warning");
        assert_eq!(stopping.reason, StopReason::Heat);
        assert_eq!(stopping.in_seconds, 60);
        assert_eq!(stopping.detail, "hot for 1 minute");

        engine.tick(at(69_999, 1_796_516_709_999));
        assert_eq!(engine.snapshot().lifecycle, SessionLifecycleState::Warning);

        let stop_effects = engine.tick(at(70_000, 1_796_516_710_000));

        assert!(stop_effects.iter().any(|effect| matches!(
            effect,
            EngineEffect::ReleaseIdleSleepAssertion {
                assertion_id: 42,
                ..
            }
        )));
        assert!(matches!(
            stop_effects.last(),
            Some(EngineEffect::NotifySafetyStopped {
                reason: StopReason::Heat,
            })
        ));
        assert_eq!(engine.snapshot().lifecycle, SessionLifecycleState::Idle);
        let last_stop = engine.snapshot().last_stop.expect("expected a heat stop");
        assert_eq!(last_stop.reason, StopReason::Heat);
        assert_eq!(last_stop.detail, "hot for 1 minute");
    }

    #[test]
    fn a_heat_warning_ends_if_the_mac_cools_before_the_stop() {
        let mut engine = PhinEngine::new();
        engine.thermal_state_changed(ThermalState::Nominal, at(0, 1_796_516_640_000));
        let start = at(1_000, 1_796_516_641_000);
        let effects = engine.start_user_session(Some(3_600), start);
        apply_idle_assertion(&mut engine, &effects, at(1_100, 1_796_516_641_100));

        engine.thermal_state_changed(ThermalState::Serious, at(10_000, 1_796_516_650_000));
        assert_eq!(
            engine.snapshot().stopping.map(|stop| stop.reason),
            Some(StopReason::Heat)
        );

        engine.thermal_state_changed(ThermalState::Fair, at(20_000, 1_796_516_660_000));

        assert_eq!(engine.snapshot().stopping, None);
        assert_eq!(engine.snapshot().lifecycle, SessionLifecycleState::Active);
        engine.tick(at(70_000, 1_796_516_710_000));
        assert_eq!(engine.snapshot().lifecycle, SessionLifecycleState::Active);
    }

    #[test]
    fn battery_temperature_must_exceed_the_limit_for_three_minutes_then_warns_and_stops() {
        let mut engine = PhinEngine::new();
        let start = at(1_000, 1_796_516_641_000);
        let effects = engine.start_user_session(Some(3_600), start);
        apply_idle_assertion(&mut engine, &effects, at(1_100, 1_796_516_641_100));

        engine.battery_temperature_changed(Some(4_500), at(10_000, 1_796_516_650_000));
        engine.tick(at(200_000, 1_796_516_840_000));
        assert_eq!(engine.snapshot().stopping, None);

        engine.battery_temperature_changed(Some(4_600), at(210_000, 1_796_516_850_000));
        engine.tick(at(389_999, 1_796_517_029_999));
        assert_eq!(engine.snapshot().stopping, None);

        let warning_effects = engine.tick(at(390_000, 1_796_517_030_000));

        assert!(matches!(
            warning_effects.first(),
            Some(EngineEffect::NotifySafetyStopComing {
                reason: StopReason::BatteryTemp,
                in_seconds: 60,
            })
        ));
        let stopping = engine
            .snapshot()
            .stopping
            .expect("expected a battery-temperature warning");
        assert_eq!(stopping.reason, StopReason::BatteryTemp);
        assert_eq!(stopping.in_seconds, 60);
        assert_eq!(
            stopping.detail,
            "battery temperature above 45 °C for 3 minutes"
        );

        let stop_effects = engine.tick(at(450_000, 1_796_517_090_000));

        assert!(stop_effects.iter().any(|effect| matches!(
            effect,
            EngineEffect::ReleaseIdleSleepAssertion {
                assertion_id: 42,
                ..
            }
        )));
        assert!(matches!(
            stop_effects.last(),
            Some(EngineEffect::NotifySafetyStopped {
                reason: StopReason::BatteryTemp,
            })
        ));
        assert_eq!(engine.snapshot().lifecycle, SessionLifecycleState::Idle);
        let last_stop = engine
            .snapshot()
            .last_stop
            .expect("expected a battery-temperature stop");
        assert_eq!(last_stop.reason, StopReason::BatteryTemp);
        assert_eq!(
            last_stop.detail,
            "battery temperature above 45 °C for 3 minutes"
        );
    }

    #[test]
    fn a_missing_battery_temperature_reading_never_blocks_and_clears_its_warning() {
        let mut engine = PhinEngine::new();
        engine.battery_temperature_changed(None, at(0, 1_796_516_640_000));
        let start = at(1_000, 1_796_516_641_000);
        let effects = engine.start_user_session(Some(3_600), start);
        assert!(
            matches!(
                effects.first(),
                Some(EngineEffect::CreateIdleSleepAssertion { .. })
            ),
            "a missing optional reading must not refuse the session"
        );
        apply_idle_assertion(&mut engine, &effects, at(1_100, 1_796_516_641_100));

        engine.battery_temperature_changed(Some(4_600), at(10_000, 1_796_516_650_000));
        engine.battery_temperature_changed(None, at(100_000, 1_796_516_740_000));
        engine.tick(at(190_000, 1_796_516_830_000));
        assert_eq!(engine.snapshot().stopping, None);

        engine.battery_temperature_changed(Some(4_600), at(200_000, 1_796_516_840_000));
        engine.tick(at(380_000, 1_796_517_020_000));
        assert_eq!(
            engine.snapshot().stopping.map(|stop| stop.reason),
            Some(StopReason::BatteryTemp)
        );

        engine.battery_temperature_changed(None, at(390_000, 1_796_517_030_000));

        assert_eq!(engine.snapshot().stopping, None);
        assert_eq!(engine.snapshot().lifecycle, SessionLifecycleState::Active);
        engine.tick(at(450_000, 1_796_517_090_000));
        assert_eq!(engine.snapshot().lifecycle, SessionLifecycleState::Active);
    }

    #[test]
    fn the_earliest_due_cap_or_safety_deadline_wins_after_a_missed_tick() {
        let mut engine = PhinEngine::new();
        engine.set_general_cap(Some(150), at(0, 1_796_516_640_000));
        engine.power_facts_changed(PowerSource::Battery, Some(75), at(0, 1_796_516_640_000));
        let start = at(1_000, 1_796_516_641_000);
        let effects = engine.start_user_session(Some(3_600), start);
        apply_idle_assertion(&mut engine, &effects, at(1_100, 1_796_516_641_100));
        engine.power_facts_changed(
            PowerSource::Battery,
            Some(20),
            at(100_000, 1_796_516_740_000),
        );

        engine.tick(at(170_000, 1_796_516_810_000));

        let last_stop = engine.snapshot().last_stop.expect("expected a stop");
        assert_eq!(last_stop.reason, StopReason::MaxTime);
        assert_eq!(engine.snapshot().lifecycle, SessionLifecycleState::Idle);
    }

    #[test]
    fn safety_limits_are_configurable_and_low_power_mode_is_part_of_the_snapshot() {
        let mut engine = PhinEngine::new();
        engine.low_power_mode_changed(true, at(0, 1_796_516_640_000));
        assert_eq!(engine.snapshot().low_power_mode, Some(true));

        engine.set_lid_open_battery_floor_percent(30, at(0, 1_796_516_640_000));
        engine.power_facts_changed(PowerSource::Battery, Some(25), at(0, 1_796_516_640_000));
        assert_eq!(
            engine
                .snapshot()
                .start_blocker
                .map(|blocker| blocker.detail),
            Some("battery at 30%, your limit".to_string())
        );

        let mut heat_engine = PhinEngine::new();
        heat_engine.set_lid_open_heat_limit(ThermalState::Fair, at(0, 1_796_516_640_000));
        heat_engine.thermal_state_changed(ThermalState::Fair, at(0, 1_796_516_640_000));
        assert_eq!(
            heat_engine
                .snapshot()
                .start_blocker
                .map(|blocker| blocker.detail),
            Some("warm for 1 minute".to_string())
        );

        let mut temperature_engine = PhinEngine::new();
        temperature_engine
            .set_battery_temperature_limit_hundredths_celsius(4_000, at(0, 1_796_516_640_000));
        temperature_engine.battery_temperature_changed(Some(4_100), at(0, 1_796_516_640_000));
        assert_eq!(
            temperature_engine
                .snapshot()
                .start_blocker
                .map(|blocker| blocker.detail),
            Some("battery temperature above 40 °C for 3 minutes".to_string())
        );
    }

    #[test]
    fn starting_is_refused_when_heat_or_battery_temperature_already_applies() {
        let mut heat_engine = PhinEngine::new();
        heat_engine.thermal_state_changed(ThermalState::Serious, at(0, 1_796_516_640_000));
        let heat_effects = heat_engine.start_user_session(Some(60), at(1_000, 1_796_516_641_000));
        assert!(heat_effects.is_empty());
        assert!(heat_engine.snapshot().sessions.is_empty());
        assert_eq!(
            heat_engine
                .snapshot()
                .start_blocker
                .map(|blocker| blocker.reason),
            Some(StopReason::Heat)
        );

        let mut temperature_engine = PhinEngine::new();
        temperature_engine.battery_temperature_changed(Some(4_600), at(0, 1_796_516_640_000));
        let temperature_effects =
            temperature_engine.start_user_session(Some(60), at(1_000, 1_796_516_641_000));
        assert!(temperature_effects.is_empty());
        assert!(temperature_engine.snapshot().sessions.is_empty());
        assert_eq!(
            temperature_engine
                .snapshot()
                .start_blocker
                .map(|blocker| blocker.reason),
            Some(StopReason::BatteryTemp)
        );
    }

    #[test]
    fn a_stale_assertion_result_after_a_safety_stop_is_released() {
        let mut engine = PhinEngine::new();
        engine.power_facts_changed(PowerSource::Battery, Some(75), at(0, 1_796_516_640_000));
        let start = at(1_000, 1_796_516_641_000);
        let effects = engine.start_user_session(Some(3_600), start);
        let EngineEffect::CreateIdleSleepAssertion {
            effect_id: idle_effect_id,
            ..
        } = effects[0]
        else {
            panic!("expected an idle assertion creation effect");
        };
        engine.power_facts_changed(
            PowerSource::Battery,
            Some(20),
            at(10_000, 1_796_516_650_000),
        );
        engine.tick(at(70_000, 1_796_516_710_000));
        assert_eq!(engine.snapshot().lifecycle, SessionLifecycleState::Idle);

        let result =
            engine.idle_assertion_applied(idle_effect_id, 42, at(71_000, 1_796_516_711_000));

        assert!(matches!(
            result.first(),
            Some(EngineEffect::ReleaseIdleSleepAssertion {
                assertion_id: 42,
                ..
            })
        ));
        assert_eq!(engine.snapshot().lifecycle, SessionLifecycleState::Idle);
    }

    #[test]
    fn a_real_sleep_ends_user_sessions_without_grace_or_an_end_action() {
        let mut engine = PhinEngine::new();
        engine.set_end_action(EndAction::LockScreen);
        let start = at(1_000, 1_796_516_641_000);
        let effects = engine.start_user_session(Some(3_600), start);
        apply_idle_assertion(&mut engine, &effects, start);
        let wake = at(601_000, 1_796_517_241_000);

        let effects = engine.system_sleep_occurred(wake, &[]);
        let snapshot = engine.snapshot();

        assert!(snapshot.sessions.is_empty());
        assert_eq!(snapshot.lifecycle, SessionLifecycleState::Idle);
        assert_eq!(
            snapshot.last_stop.map(|stop| (stop.reason, stop.detail)),
            Some((StopReason::MacSleep, "your Mac went to sleep".to_string()))
        );
        assert_eq!(snapshot.awake_period_started_at_continuous_ms, None);
        assert!(effects.iter().any(|effect| matches!(
            effect,
            EngineEffect::ReleaseIdleSleepAssertion {
                assertion_id: 42,
                ..
            }
        )));
        assert!(
            !effects
                .iter()
                .any(|effect| matches!(effect, EngineEffect::LockScreen | EngineEffect::SleepNow))
        );
    }

    #[test]
    fn a_live_agent_session_within_its_limits_survives_a_real_sleep() {
        let mut engine = PhinEngine::new();
        let process = ProcessIdentity {
            pid: 123,
            start_identity: 9,
        };
        let start = at(1_000, 1_796_516_641_000);
        let effects = engine.start_user_session(Some(3_600), start);
        apply_idle_assertion(&mut engine, &effects, start);
        engine.start_agent_session(Some(4 * 3_600), process, start.after_seconds(60));
        let original_agent_end = engine.snapshot().sessions[1].ends_at_continuous_ms;
        let wake = at(601_000, 1_796_517_241_000);

        let effects = engine.system_sleep_occurred(wake, &[process]);
        let snapshot = engine.snapshot();

        assert_eq!(snapshot.sessions.len(), 1);
        assert_eq!(snapshot.sessions[0].owner, SessionOwner::Agent);
        assert_eq!(
            snapshot.sessions[0].ends_at_continuous_ms,
            original_agent_end
        );
        assert_eq!(
            snapshot.awake_period_started_at_continuous_ms,
            Some(wake.continuous_ms)
        );
        assert_eq!(
            snapshot.cap_ends_at_continuous_ms,
            Some(wake.continuous_ms + DEFAULT_GENERAL_CAP_SECONDS * 1_000)
        );
        assert_eq!(snapshot.lifecycle, SessionLifecycleState::Active);
        assert_eq!(
            snapshot.last_stop.map(|stop| stop.reason),
            Some(StopReason::MacSleep)
        );
        assert!(!effects.iter().any(|effect| matches!(
            effect,
            EngineEffect::ReleaseIdleSleepAssertion { .. }
                | EngineEffect::CreateIdleSleepAssertion { .. }
        )));
    }

    #[test]
    fn an_agent_session_that_exited_or_exceeded_its_limits_does_not_survive_a_real_sleep() {
        let mut engine = PhinEngine::new();
        let expired_but_alive = ProcessIdentity {
            pid: 123,
            start_identity: 9,
        };
        let fresh_but_exited = ProcessIdentity {
            pid: 124,
            start_identity: 1,
        };
        let start = at(1_000, 1_796_516_641_000);
        let effects = engine.start_agent_session(Some(60), expired_but_alive, start);
        apply_idle_assertion(&mut engine, &effects, start);
        engine.start_agent_session(Some(4 * 3_600), fresh_but_exited, start);
        let wake = at(601_000, 1_796_517_241_000);

        let effects = engine.system_sleep_occurred(wake, &[expired_but_alive]);
        let snapshot = engine.snapshot();

        assert!(snapshot.sessions.is_empty());
        assert_eq!(snapshot.lifecycle, SessionLifecycleState::Idle);
        assert_eq!(snapshot.awake_period_started_at_continuous_ms, None);
        assert!(matches!(
            effects.as_slice(),
            [EngineEffect::ReleaseIdleSleepAssertion {
                assertion_id: 42,
                ..
            }]
        ));
    }

    #[test]
    fn stop_keeping_awake_pauses_automatic_requests() {
        let mut engine = PhinEngine::new();
        let process = ProcessIdentity {
            pid: 123,
            start_identity: 9,
        };
        let start = at(1_000, 1_796_516_641_000);
        let effects = engine.start_user_session(Some(3_600), start);
        apply_idle_assertion(&mut engine, &effects, start);

        engine.stop_all_sessions(start.after_seconds(60));
        let snapshot = engine.snapshot();
        assert!(snapshot.automatic_requests_paused);

        let effects = engine.start_agent_session(Some(3_600), process, start.after_seconds(90));

        assert!(effects.is_empty());
        assert!(engine.snapshot().sessions.is_empty());
        assert!(engine.snapshot().automatic_requests_paused);
    }

    #[test]
    fn resume_lifts_the_automatic_request_pause() {
        let mut engine = PhinEngine::new();
        let process = ProcessIdentity {
            pid: 123,
            start_identity: 9,
        };
        let start = at(1_000, 1_796_516_641_000);
        let effects = engine.start_user_session(Some(3_600), start);
        apply_idle_assertion(&mut engine, &effects, start);
        engine.stop_all_sessions(start.after_seconds(60));

        engine.resume_automatic_requests(start.after_seconds(90));
        let effects = engine.start_agent_session(Some(3_600), process, start.after_seconds(120));

        assert!(!engine.snapshot().automatic_requests_paused);
        assert!(matches!(
            effects.first(),
            Some(EngineEffect::CreateIdleSleepAssertion { .. })
        ));
        assert_eq!(engine.snapshot().sessions.len(), 1);
        assert_eq!(engine.snapshot().sessions[0].owner, SessionOwner::Agent);
    }

    #[test]
    fn starting_a_user_session_or_a_real_sleep_lifts_the_automatic_request_pause() {
        let start = at(1_000, 1_796_516_641_000);

        let mut user_engine = PhinEngine::new();
        let effects = user_engine.start_user_session(Some(3_600), start);
        apply_idle_assertion(&mut user_engine, &effects, start);
        user_engine.stop_all_sessions(start.after_seconds(60));
        user_engine.start_user_session(Some(3_600), start.after_seconds(90));
        assert!(!user_engine.snapshot().automatic_requests_paused);

        let mut sleep_engine = PhinEngine::new();
        let effects = sleep_engine.start_user_session(Some(3_600), start);
        apply_idle_assertion(&mut sleep_engine, &effects, start);
        sleep_engine.stop_all_sessions(start.after_seconds(60));
        sleep_engine.system_sleep_occurred(start.after_seconds(600), &[]);
        assert!(!sleep_engine.snapshot().automatic_requests_paused);
    }

    #[test]
    fn same_boot_recovery_restores_sessions_with_their_original_deadlines() {
        let mut engine = PhinEngine::new();
        let start = at(1_000, 1_796_516_641_000);
        let effects = engine.start_user_session(Some(1_800), start);
        apply_idle_assertion(&mut engine, &effects, start);
        let original_end = engine.snapshot().sessions[0].ends_at_continuous_ms;
        let state = engine.persistent_state();
        let restart = at(61_000, 1_796_516_701_000);

        let mut recovered = PhinEngine::new();
        let effects = recovered.restore_persistent_state(state, restart, true, &[]);
        let snapshot = recovered.snapshot();

        assert_eq!(snapshot.sessions.len(), 1);
        assert_eq!(snapshot.sessions[0].session_id, "user-1");
        assert_eq!(
            snapshot.sessions[0].started_at_continuous_ms,
            start.continuous_ms
        );
        assert_eq!(snapshot.sessions[0].ends_at_continuous_ms, original_end);
        assert_eq!(
            snapshot.awake_period_started_at_continuous_ms,
            Some(start.continuous_ms)
        );
        assert_eq!(snapshot.lifecycle, SessionLifecycleState::Starting);
        assert!(matches!(
            effects.first(),
            Some(EngineEffect::CreateIdleSleepAssertion { .. })
        ));
        apply_idle_assertion(&mut recovered, &effects, restart);
        assert_eq!(
            recovered.snapshot().lifecycle,
            SessionLifecycleState::Active
        );
    }

    #[test]
    fn same_boot_recovery_does_not_restore_sessions_after_their_awake_budget_is_spent() {
        let mut engine = PhinEngine::new();
        let start = at(1_000, 1_796_516_641_000);
        engine.set_general_cap(Some(3_600), at(0, 1_796_516_640_000));
        let effects = engine.start_user_session(None, start);
        apply_idle_assertion(&mut engine, &effects, start);
        let state = engine.persistent_state();
        let restart = start.after_seconds(3_601);

        let mut recovered = PhinEngine::new();
        recovered.set_general_cap(Some(3_600), at(0, 1_796_516_640_000));
        let effects = recovered.restore_persistent_state(state, restart, true, &[]);

        assert!(recovered.snapshot().sessions.is_empty());
        assert_eq!(
            recovered.snapshot().awake_period_started_at_continuous_ms,
            None
        );
        assert!(effects.is_empty());
    }

    #[test]
    fn same_boot_recovery_preserves_the_automatic_request_pause() {
        let start = at(1_000, 1_796_516_641_000);
        let mut engine = PhinEngine::new();
        let effects = engine.start_user_session(Some(3_600), start);
        apply_idle_assertion(&mut engine, &effects, start);
        engine.stop_all_sessions(start.after_seconds(60));
        let state = engine.persistent_state();

        let mut recovered = PhinEngine::new();
        recovered.restore_persistent_state(state, start.after_seconds(90), true, &[]);

        assert!(recovered.snapshot().automatic_requests_paused);
        recovered.resume_automatic_requests(start.after_seconds(120));
        assert!(!recovered.snapshot().automatic_requests_paused);
    }

    #[test]
    fn recovery_after_a_reboot_ends_saved_sessions_and_lifts_the_pause() {
        let mut engine = PhinEngine::new();
        let start = at(1_000, 1_796_516_641_000);
        let effects = engine.start_user_session(Some(3_600), start);
        apply_idle_assertion(&mut engine, &effects, start);
        engine.stop_all_sessions(start.after_seconds(60));
        assert!(engine.snapshot().automatic_requests_paused);
        let state = engine.persistent_state();

        let mut recovered = PhinEngine::new();
        let effects =
            recovered.restore_persistent_state(state, start.after_seconds(120), false, &[]);

        assert!(recovered.snapshot().sessions.is_empty());
        assert!(!recovered.snapshot().automatic_requests_paused);
        assert_eq!(
            recovered.snapshot().awake_period_started_at_continuous_ms,
            None
        );
        assert!(effects.is_empty());
    }

    #[test]
    fn same_boot_recovery_restores_the_remaining_grace_period() {
        let mut engine = PhinEngine::new();
        let start = at(1_000, 1_796_516_641_000);
        let effects = engine.start_user_session(Some(60), start);
        apply_idle_assertion(&mut engine, &effects, start);
        let expiry = start.after_seconds(60);
        engine.tick(expiry);
        assert_eq!(engine.snapshot().lifecycle, SessionLifecycleState::Grace);
        let state = engine.persistent_state();
        let restart = expiry.after_seconds(30);

        let mut recovered = PhinEngine::new();
        let effects = recovered.restore_persistent_state(state, restart, true, &[]);

        assert!(matches!(
            effects.first(),
            Some(EngineEffect::CreateIdleSleepAssertion { .. })
        ));
        assert_eq!(recovered.snapshot().lifecycle, SessionLifecycleState::Grace);
        assert_eq!(
            recovered.snapshot().grace_ends_at_continuous_ms,
            Some(expiry.after_seconds(GRACE_SECONDS).continuous_ms)
        );
        apply_idle_assertion(&mut recovered, &effects, restart);
        let release = recovered.tick(expiry.after_seconds(GRACE_SECONDS));
        assert!(release.iter().any(|effect| matches!(
            effect,
            EngineEffect::ReleaseIdleSleepAssertion {
                assertion_id: 42,
                ..
            }
        )));
        assert_eq!(recovered.snapshot().lifecycle, SessionLifecycleState::Idle);
    }

    #[test]
    fn same_boot_recovery_revalidates_agent_process_identity() {
        let live = ProcessIdentity {
            pid: 123,
            start_identity: 9,
        };
        let exited = ProcessIdentity {
            pid: 124,
            start_identity: 1,
        };
        let mut engine = PhinEngine::new();
        let start = at(1_000, 1_796_516_641_000);
        let effects = engine.start_agent_session(Some(3_600), live, start);
        apply_idle_assertion(&mut engine, &effects, start);
        engine.start_agent_session(Some(3_600), exited, start.after_seconds(1));
        let state = engine.persistent_state();

        let mut recovered = PhinEngine::new();
        recovered.restore_persistent_state(state, start.after_seconds(60), true, &[live]);
        let snapshot = recovered.snapshot();

        assert_eq!(snapshot.sessions.len(), 1);
        assert_eq!(snapshot.sessions[0].session_id, "agent-1");
        assert_eq!(snapshot.sessions[0].owner, SessionOwner::Agent);
    }

    #[test]
    fn same_boot_recovery_preserves_the_remaining_safety_warning() {
        let start = at(1_000, 1_796_516_641_000);
        let mut engine = PhinEngine::new();
        engine.power_facts_changed(PowerSource::Battery, Some(75), at(0, 1_796_516_640_000));
        let effects = engine.start_user_session(Some(3_600), start);
        apply_idle_assertion(&mut engine, &effects, start);
        engine.power_facts_changed(PowerSource::Battery, Some(20), start.after_seconds(10));
        assert_eq!(
            engine.snapshot().stopping.map(|stopping| stopping.reason),
            Some(StopReason::BatteryFloor)
        );
        let state = engine.persistent_state();
        let restart = start.after_seconds(40);

        let mut recovered = PhinEngine::new();
        recovered.power_facts_changed(PowerSource::Battery, Some(20), restart);
        let effects = recovered.restore_persistent_state(state, restart, true, &[]);
        assert_eq!(recovered.snapshot().sessions.len(), 1);
        assert!(
            effects
                .iter()
                .any(|effect| matches!(effect, EngineEffect::CreateIdleSleepAssertion { .. }))
        );
        apply_idle_assertion(&mut recovered, &effects, restart);
        let snapshot = recovered.snapshot();
        let stopping = snapshot
            .stopping
            .expect("the safety warning should continue");
        assert_eq!(stopping.reason, StopReason::BatteryFloor);
        assert_eq!(stopping.in_seconds, 30);
        let effects = recovered.tick(start.after_seconds(70));
        assert!(effects.iter().any(|effect| matches!(
            effect,
            EngineEffect::AppendLog { entry }
                if entry.kind == LogEventKind::SessionStopped
                    && entry.reason == Some(StopReason::BatteryFloor)
        )));
    }

    #[test]
    fn same_boot_recovery_starts_a_safety_warning_for_a_newly_unsafe_fact() {
        let start = at(1_000, 1_796_516_641_000);
        let mut engine = PhinEngine::new();
        engine.power_facts_changed(PowerSource::Battery, Some(75), at(0, 1_796_516_640_000));
        let effects = engine.start_user_session(Some(3_600), start);
        apply_idle_assertion(&mut engine, &effects, start);
        let state = engine.persistent_state();
        let restart = start.after_seconds(30);

        let mut recovered = PhinEngine::new();
        recovered.power_facts_changed(PowerSource::Battery, Some(20), restart);
        let effects = recovered.restore_persistent_state(state, restart, true, &[]);
        apply_idle_assertion(&mut recovered, &effects, restart);
        let snapshot = recovered.snapshot();

        let stopping = snapshot
            .stopping
            .expect("current safety should be revalidated");
        assert_eq!(stopping.reason, StopReason::BatteryFloor);
        assert_eq!(stopping.in_seconds, 60);
        let effects = recovered.tick(restart.after_seconds(60));
        assert!(effects.iter().any(|effect| matches!(
            effect,
            EngineEffect::AppendLog { entry }
                if entry.kind == LogEventKind::SessionStopped
                    && entry.reason == Some(StopReason::BatteryFloor)
        )));
    }

    #[test]
    fn same_boot_recovery_does_not_reacquire_power_after_a_safety_stop_deadline_passed() {
        let start = at(1_000, 1_796_516_641_000);
        let mut engine = PhinEngine::new();
        engine.power_facts_changed(PowerSource::Battery, Some(75), at(0, 1_796_516_640_000));
        let effects = engine.start_user_session(Some(3_600), start);
        apply_idle_assertion(&mut engine, &effects, start);
        engine.power_facts_changed(PowerSource::Battery, Some(20), start.after_seconds(10));
        let state = engine.persistent_state();
        let restart = start.after_seconds(80);

        let mut recovered = PhinEngine::new();
        recovered.power_facts_changed(PowerSource::Battery, Some(20), restart);
        let effects = recovered.restore_persistent_state(state, restart, true, &[]);
        let snapshot = recovered.snapshot();

        assert!(snapshot.sessions.is_empty());
        assert_eq!(
            snapshot.last_stop.map(|last_stop| last_stop.reason),
            Some(StopReason::BatteryFloor)
        );
        assert!(
            !effects
                .iter()
                .any(|effect| matches!(effect, EngineEffect::CreateIdleSleepAssertion { .. }))
        );
        assert!(effects.iter().any(|effect| matches!(
            effect,
            EngineEffect::AppendLog { entry }
                if entry.kind == LogEventKind::SessionStopped
                    && entry.reason == Some(StopReason::BatteryFloor)
        )));
    }

    #[test]
    fn settings_round_trip_as_one_value_and_are_visible_in_the_snapshot() {
        let mut engine = PhinEngine::new();
        let at = at(0, 1_796_516_640_000);
        engine.set_end_action(EndAction::LockScreen);
        engine.set_general_cap(Some(28_800), at);
        engine.set_keep_screen_on(false, at);
        engine.set_lid_open_battery_floor_percent(30, at);
        engine.set_lid_open_heat_limit(ThermalState::Fair, at);
        engine.set_battery_temperature_limit_hundredths_celsius(4_000, at);

        let settings = engine.settings();
        let mut restored = PhinEngine::new();
        restored.apply_settings(settings, at);
        let snapshot = restored.snapshot();

        assert_eq!(settings.end_action, EndAction::LockScreen);
        assert_eq!(settings.general_cap_seconds, Some(28_800));
        assert!(!settings.keep_screen_on);
        assert_eq!(settings.lid_open_battery_floor_percent, 30);
        assert_eq!(settings.lid_open_heat_limit, ThermalState::Fair);
        assert_eq!(settings.battery_temperature_limit_hundredths_celsius, 4_000);
        assert_eq!(snapshot.end_action, EndAction::LockScreen);
        assert_eq!(snapshot.general_cap_seconds, Some(28_800));
        assert!(!snapshot.keep_screen_on);
        assert_eq!(snapshot.lid_open_battery_floor_percent, 30);
        assert_eq!(snapshot.lid_open_heat_limit, ThermalState::Fair);
        assert_eq!(snapshot.battery_temperature_limit_hundredths_celsius, 4_000);
    }

    #[test]
    fn starts_and_stops_emit_local_log_entries_with_reasons() {
        let mut engine = PhinEngine::new();
        let start = at(1_000, 1_796_516_641_000);
        let effects = engine.start_user_session(Some(60), start);

        assert!(effects.iter().any(|effect| matches!(
            effect,
            EngineEffect::AppendLog { entry }
                if entry.kind == LogEventKind::SessionStarted
                    && entry.session_id == "user-1"
                    && entry.owner == SessionOwner::User
                    && entry.ends_at_unix_ms == Some(start.after_seconds(60).unix_ms)
        )));
        apply_idle_assertion(&mut engine, &effects, start);

        let effects = engine.tick(start.after_seconds(60));

        assert!(effects.iter().any(|effect| matches!(
            effect,
            EngineEffect::AppendLog { entry }
                if entry.kind == LogEventKind::SessionStopped
                    && entry.session_id == "user-1"
                    && entry.owner == SessionOwner::User
                    && entry.reason == Some(StopReason::Timer)
        )));
    }

    #[test]
    fn stop_keeping_awake_logs_each_session_with_the_user_stop_reason() {
        let mut engine = PhinEngine::new();
        let process = ProcessIdentity {
            pid: 123,
            start_identity: 9,
        };
        let start = at(1_000, 1_796_516_641_000);
        let effects = engine.start_user_session(Some(3_600), start);
        apply_idle_assertion(&mut engine, &effects, start);
        engine.start_agent_session(Some(3_600), process, start.after_seconds(1));
        let stop_at = start.after_seconds(60);

        let effects = engine.stop_all_sessions(stop_at);
        let stopped: Vec<_> = effects
            .iter()
            .filter_map(|effect| {
                if let EngineEffect::AppendLog { entry } = effect {
                    (entry.kind == LogEventKind::SessionStopped).then_some(entry)
                } else {
                    None
                }
            })
            .collect();

        assert_eq!(stopped.len(), 2);
        assert!(
            stopped
                .iter()
                .all(|entry| entry.reason == Some(StopReason::UserStop))
        );
        assert!(stopped.iter().any(|entry| entry.session_id == "user-1"));
        assert!(stopped.iter().any(|entry| entry.session_id == "agent-1"));
    }

    #[test]
    fn cap_safety_and_real_sleep_stops_log_their_reasons() {
        let start = at(1_000, 1_796_516_641_000);

        let mut cap_engine = PhinEngine::new();
        cap_engine.set_general_cap(Some(60), at(0, 1_796_516_640_000));
        let effects = cap_engine.start_user_session(None, start);
        apply_idle_assertion(&mut cap_engine, &effects, start);
        let effects = cap_engine.tick(start.after_seconds(60));
        assert!(effects.iter().any(|effect| matches!(
            effect,
            EngineEffect::AppendLog { entry }
                if entry.kind == LogEventKind::SessionStopped
                    && entry.reason == Some(StopReason::MaxTime)
        )));

        let mut safety_engine = PhinEngine::new();
        safety_engine.power_facts_changed(PowerSource::Battery, Some(75), at(0, 1_796_516_640_000));
        let effects = safety_engine.start_user_session(Some(3_600), start);
        apply_idle_assertion(&mut safety_engine, &effects, start);
        safety_engine.power_facts_changed(PowerSource::Battery, Some(20), start.after_seconds(9));
        let effects = safety_engine.tick(start.after_seconds(69));
        assert!(effects.iter().any(|effect| matches!(
            effect,
            EngineEffect::AppendLog { entry }
                if entry.kind == LogEventKind::SessionStopped
                    && entry.reason == Some(StopReason::BatteryFloor)
        )));

        let mut sleep_engine = PhinEngine::new();
        let effects = sleep_engine.start_user_session(Some(3_600), start);
        apply_idle_assertion(&mut sleep_engine, &effects, start);
        let effects = sleep_engine.system_sleep_occurred(start.after_seconds(600), &[]);
        assert!(effects.iter().any(|effect| matches!(
            effect,
            EngineEffect::AppendLog { entry }
                if entry.kind == LogEventKind::SessionStopped
                    && entry.reason == Some(StopReason::MacSleep)
        )));
    }
}
