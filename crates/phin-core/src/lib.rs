pub type ContinuousMillis = u64;
pub type UnixMillis = u64;

pub const DEFAULT_GENERAL_CAP_SECONDS: u64 = 12 * 60 * 60;
pub const GRACE_SECONDS: u64 = 3 * 60;
pub const CAP_WARNING_SECONDS: u64 = 60;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionOwner {
    User,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PowerSource {
    Unknown,
    PowerAdapter,
    Battery,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EndAction {
    SleepAsUsual,
    LockScreen,
    SleepNow,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StopReason {
    Timer,
    UserStop,
    MaxTime,
}

impl StopReason {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Timer => "timer",
            Self::UserStop => "user_stop",
            Self::MaxTime => "max_time",
        }
    }

    fn detail(self) -> &'static str {
        match self {
            Self::Timer => "the session timer ended",
            Self::UserStop => "stopped from the Phin menu",
            Self::MaxTime => "the awake-time limit was reached",
        }
    }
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LastStopSnapshot {
    pub at_unix_ms: UnixMillis,
    pub reason: StopReason,
    pub detail: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EngineSnapshot {
    pub lifecycle: SessionLifecycleState,
    pub sessions: Vec<SessionSnapshot>,
    pub lid_guidance: LidGuidance,
    pub lid_closed: Option<bool>,
    pub power_source: PowerSource,
    pub end_action: EndAction,
    pub keep_screen_on: bool,
    pub awake_period_started_at_continuous_ms: Option<ContinuousMillis>,
    pub cap_ends_at_continuous_ms: Option<ContinuousMillis>,
    pub cap_ends_at_unix_ms: Option<UnixMillis>,
    pub grace_ends_at_continuous_ms: Option<ContinuousMillis>,
    pub grace_ends_at_unix_ms: Option<UnixMillis>,
    pub stopping: Option<StoppingSnapshot>,
    pub last_stop: Option<LastStopSnapshot>,
    pub last_error: Option<String>,
}

#[derive(Debug, Clone)]
struct Session {
    session_id: String,
    owner: SessionOwner,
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
    general_cap_seconds: Option<u64>,
    end_action: EndAction,
    keep_screen_on: bool,
    power_source: PowerSource,
    lid_closed: Option<bool>,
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
            general_cap_seconds: Some(DEFAULT_GENERAL_CAP_SECONDS),
            end_action: EndAction::SleepAsUsual,
            keep_screen_on: true,
            power_source: PowerSource::Unknown,
            lid_closed: None,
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
        self.grace_ends_at = None;
        if self.awake_period_started_at.is_none() {
            self.awake_period_started_at = Some(at);
        }

        let ends_at = requested_end.map(|end| self.clamp_to_cap(end));
        let session_id = format!("user-{}", self.next_user_session_number);
        self.next_user_session_number += 1;
        self.sessions.push(Session {
            session_id,
            owner: SessionOwner::User,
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
        self.sessions.clear();
        self.record_last_stop(StopReason::UserStop, at);
        self.release_awake_period()
    }

    pub fn tick(&mut self, at: EngineTime) -> Vec<EngineEffect> {
        self.last_time = at;
        if self.awake_period_started_at.is_none() {
            return Vec::new();
        }

        if let Some(cap_end) = self.cap_end_at()
            && at.continuous_ms >= cap_end.continuous_ms
        {
            self.sessions.clear();
            self.grace_ends_at = None;
            self.record_last_stop(StopReason::MaxTime, at);
            return self.end_without_grace();
        }

        if let Some(grace_end) = self.grace_ends_at {
            if at.continuous_ms >= grace_end.continuous_ms {
                return self.release_awake_period();
            }
            return Vec::new();
        }

        let before = self.sessions.len();
        self.sessions.retain(|session| {
            session
                .ends_at
                .is_none_or(|end| at.continuous_ms < end.continuous_ms)
        });
        if self.sessions.len() == before {
            return Vec::new();
        }
        if self.sessions.is_empty() {
            self.finish_last_session_natural_end(at)
        } else {
            self.sync_display_assertion()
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
        if self.pending_idle_apply_effect_id == Some(effect_id) && !self.sessions.is_empty() {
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
        self.power_source = source;
        self.tick(at)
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
            end_action: self.end_action,
            keep_screen_on: self.keep_screen_on,
            awake_period_started_at_continuous_ms: self
                .awake_period_started_at
                .map(|start| start.continuous_ms),
            cap_ends_at_continuous_ms: cap_end.map(|end| end.continuous_ms),
            cap_ends_at_unix_ms: cap_end.map(|end| end.unix_ms),
            grace_ends_at_continuous_ms: self.grace_ends_at.map(|end| end.continuous_ms),
            grace_ends_at_unix_ms: self.grace_ends_at.map(|end| end.unix_ms),
            stopping,
            last_stop: self.last_stop.clone(),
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
        if self.sessions.is_empty() || self.active_idle_assertion_id.is_none() {
            return None;
        }
        let cap_end = self.cap_end_at()?;
        if cap_end.continuous_ms <= self.last_time.continuous_ms {
            return None;
        }
        let remaining_ms = cap_end.continuous_ms - self.last_time.continuous_ms;
        if remaining_ms > CAP_WARNING_SECONDS * 1_000 {
            return None;
        }
        Some(StoppingSnapshot {
            in_seconds: remaining_ms.div_ceil(1_000),
            reason: StopReason::MaxTime,
            detail: "the awake-time limit is near".to_string(),
        })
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

    fn record_last_stop(&mut self, reason: StopReason, at: EngineTime) {
        self.last_stop = Some(LastStopSnapshot {
            at_unix_ms: at.unix_ms,
            reason,
            detail: reason.detail().to_string(),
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
        assert!(matches!(
            expiry_effects.first(),
            Some(EngineEffect::ReleaseDisplaySleepAssertion {
                assertion_id: 78,
                ..
            })
        ));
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

        assert!(matches!(
            stop_effects.last(),
            Some(EngineEffect::ReleaseIdleSleepAssertion {
                assertion_id: 42,
                ..
            })
        ));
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
}
