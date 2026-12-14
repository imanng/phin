pub type ContinuousMillis = u64;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionLifecycleState {
    Idle,
    Starting,
    Active,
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
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LidGuidance {
    KeepOpenNotSetUp,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserSessionSnapshot {
    pub session_id: String,
    pub started_at_continuous_ms: ContinuousMillis,
    pub ends_at_continuous_ms: ContinuousMillis,
    pub ends_at_unix_ms: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EngineSnapshot {
    pub lifecycle: SessionLifecycleState,
    pub user_session: Option<UserSessionSnapshot>,
    pub lid_guidance: LidGuidance,
    pub last_error: Option<String>,
}

#[derive(Debug)]
pub struct PhinEngine {
    next_effect_id: u64,
    lifecycle: SessionLifecycleState,
    user_session: Option<UserSessionSnapshot>,
    pending_apply_effect_id: Option<u64>,
    active_assertion_id: Option<u32>,
    last_error: Option<String>,
    next_user_session_number: u64,
}

impl PhinEngine {
    pub fn new() -> Self {
        Self {
            next_effect_id: 1,
            lifecycle: SessionLifecycleState::Idle,
            user_session: None,
            pending_apply_effect_id: None,
            active_assertion_id: None,
            last_error: None,
            next_user_session_number: 1,
        }
    }

    pub fn start_user_session(
        &mut self,
        duration_seconds: u64,
        now: ContinuousMillis,
        unix_now_ms: u64,
    ) -> Vec<EngineEffect> {
        if self.user_session.is_some() {
            return Vec::new();
        }
        let effect_id = self.take_next_effect_id();
        self.lifecycle = SessionLifecycleState::Starting;
        let session_id = format!("user-{}", self.next_user_session_number);
        self.next_user_session_number += 1;
        self.user_session = Some(UserSessionSnapshot {
            session_id,
            started_at_continuous_ms: now,
            ends_at_continuous_ms: now.saturating_add(duration_seconds.saturating_mul(1_000)),
            ends_at_unix_ms: unix_now_ms.saturating_add(duration_seconds.saturating_mul(1_000)),
        });
        self.pending_apply_effect_id = Some(effect_id);
        self.last_error = None;
        vec![EngineEffect::CreateIdleSleepAssertion {
            effect_id,
            assertion_name: "Phin: Keep awake".to_string(),
        }]
    }

    pub fn idle_assertion_applied(
        &mut self,
        effect_id: u64,
        assertion_id: u32,
        _now: ContinuousMillis,
    ) -> Vec<EngineEffect> {
        if self.active_assertion_id == Some(assertion_id) {
            return Vec::new();
        }
        if self.pending_apply_effect_id == Some(effect_id) && self.user_session.is_some() {
            self.pending_apply_effect_id = None;
            self.active_assertion_id = Some(assertion_id);
            self.lifecycle = SessionLifecycleState::Active;
            return Vec::new();
        }

        let release_effect_id = self.take_next_effect_id();
        vec![EngineEffect::ReleaseIdleSleepAssertion {
            effect_id: release_effect_id,
            assertion_id,
        }]
    }

    pub fn stop_all_sessions(&mut self, _now: ContinuousMillis) -> Vec<EngineEffect> {
        self.end_user_session()
    }

    pub fn tick(&mut self, now: ContinuousMillis) -> Vec<EngineEffect> {
        if self
            .user_session
            .as_ref()
            .is_some_and(|session| now >= session.ends_at_continuous_ms)
        {
            return self.end_user_session();
        }
        Vec::new()
    }

    pub fn idle_assertion_failed(
        &mut self,
        effect_id: u64,
        message: String,
        _now: ContinuousMillis,
    ) -> Vec<EngineEffect> {
        if self.pending_apply_effect_id == Some(effect_id) {
            self.pending_apply_effect_id = None;
            self.user_session = None;
            self.lifecycle = SessionLifecycleState::Idle;
            self.last_error = Some(message);
        }
        Vec::new()
    }

    pub fn snapshot(&self) -> EngineSnapshot {
        EngineSnapshot {
            lifecycle: self.lifecycle,
            user_session: self.user_session.clone(),
            lid_guidance: LidGuidance::KeepOpenNotSetUp,
            last_error: self.last_error.clone(),
        }
    }

    fn end_user_session(&mut self) -> Vec<EngineEffect> {
        self.user_session = None;
        self.pending_apply_effect_id = None;
        self.lifecycle = SessionLifecycleState::Idle;
        if let Some(assertion_id) = self.active_assertion_id.take() {
            let effect_id = self.take_next_effect_id();
            return vec![EngineEffect::ReleaseIdleSleepAssertion {
                effect_id,
                assertion_id,
            }];
        }
        Vec::new()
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

    #[test]
    fn new_engine_starts_idle() {
        let engine = PhinEngine::new();

        assert_eq!(engine.snapshot().lifecycle, SessionLifecycleState::Idle);
    }

    #[test]
    fn lid_guidance_stays_open_until_lid_closed_mode_is_set_up() {
        let engine = PhinEngine::new();

        assert_eq!(
            engine.snapshot().lid_guidance,
            LidGuidance::KeepOpenNotSetUp
        );
    }

    #[test]
    fn starting_a_user_session_requests_an_idle_sleep_assertion() {
        let mut engine = PhinEngine::new();

        let effects = engine.start_user_session(3_600, 1_000, 1_796_516_640_000);

        assert_eq!(
            effects,
            vec![EngineEffect::CreateIdleSleepAssertion {
                effect_id: 1,
                assertion_name: "Phin: Keep awake".to_string(),
            }]
        );
        assert_eq!(engine.snapshot().lifecycle, SessionLifecycleState::Starting);
    }

    #[test]
    fn confirmed_assertion_activates_the_user_session() {
        let mut engine = PhinEngine::new();
        let effects = engine.start_user_session(3_600, 1_000, 1_796_516_640_000);
        let EngineEffect::CreateIdleSleepAssertion { effect_id, .. } = effects[0] else {
            panic!("expected an assertion creation effect");
        };

        let followup = engine.idle_assertion_applied(effect_id, 42, 1_500);

        assert!(followup.is_empty());
        let snapshot = engine.snapshot();
        assert_eq!(snapshot.lifecycle, SessionLifecycleState::Active);
        let session = snapshot.user_session.expect("expected a user session");
        assert_eq!(session.started_at_continuous_ms, 1_000);
        assert_eq!(session.ends_at_continuous_ms, 3_601_000);
    }

    #[test]
    fn a_failed_assertion_returns_to_idle_with_the_error_visible() {
        let mut engine = PhinEngine::new();
        let effects = engine.start_user_session(3_600, 1_000, 1_796_516_640_000);
        let EngineEffect::CreateIdleSleepAssertion { effect_id, .. } = effects[0] else {
            panic!("expected an assertion creation effect");
        };

        let followup =
            engine.idle_assertion_failed(effect_id, "injected failure".to_string(), 1_500);

        assert!(followup.is_empty());
        let snapshot = engine.snapshot();
        assert_eq!(snapshot.lifecycle, SessionLifecycleState::Idle);
        assert_eq!(snapshot.user_session, None);
        assert_eq!(snapshot.last_error.as_deref(), Some("injected failure"));
    }

    #[test]
    fn stopping_an_active_session_releases_its_assertion() {
        let mut engine = PhinEngine::new();
        let effects = engine.start_user_session(3_600, 1_000, 1_796_516_640_000);
        let EngineEffect::CreateIdleSleepAssertion { effect_id, .. } = effects[0] else {
            panic!("expected an assertion creation effect");
        };
        engine.idle_assertion_applied(effect_id, 42, 1_500);

        let effects = engine.stop_all_sessions(2_000);

        assert_eq!(
            effects,
            vec![EngineEffect::ReleaseIdleSleepAssertion {
                effect_id: 2,
                assertion_id: 42,
            }]
        );
        let snapshot = engine.snapshot();
        assert_eq!(snapshot.lifecycle, SessionLifecycleState::Idle);
        assert_eq!(snapshot.user_session, None);
    }

    #[test]
    fn a_session_expires_on_the_fake_continuous_clock() {
        let mut engine = PhinEngine::new();
        let effects = engine.start_user_session(3_600, 1_000, 1_796_516_640_000);
        let EngineEffect::CreateIdleSleepAssertion { effect_id, .. } = effects[0] else {
            panic!("expected an assertion creation effect");
        };
        engine.idle_assertion_applied(effect_id, 42, 1_500);

        assert!(engine.tick(3_600_999).is_empty());
        assert_eq!(engine.snapshot().lifecycle, SessionLifecycleState::Active);

        let effects = engine.tick(3_601_000);

        assert_eq!(
            effects,
            vec![EngineEffect::ReleaseIdleSleepAssertion {
                effect_id: 2,
                assertion_id: 42,
            }]
        );
        assert_eq!(engine.snapshot().lifecycle, SessionLifecycleState::Idle);
    }

    #[test]
    fn stopping_while_an_assertion_is_pending_releases_its_late_result() {
        let mut engine = PhinEngine::new();
        let effects = engine.start_user_session(3_600, 1_000, 1_796_516_640_000);
        let EngineEffect::CreateIdleSleepAssertion { effect_id, .. } = effects[0] else {
            panic!("expected an assertion creation effect");
        };

        assert!(engine.stop_all_sessions(1_500).is_empty());
        assert_eq!(engine.snapshot().lifecycle, SessionLifecycleState::Idle);

        let effects = engine.idle_assertion_applied(effect_id, 42, 1_600);

        assert_eq!(
            effects,
            vec![EngineEffect::ReleaseIdleSleepAssertion {
                effect_id: 2,
                assertion_id: 42,
            }]
        );
        assert_eq!(engine.snapshot().lifecycle, SessionLifecycleState::Idle);
    }

    #[test]
    fn starting_twice_does_not_replace_or_duplicate_the_user_session() {
        let mut engine = PhinEngine::new();
        let first = engine.start_user_session(3_600, 1_000, 1_796_516_640_000);

        let second = engine.start_user_session(3_600, 2_000, 1_796_516_640_000);

        assert_eq!(first.len(), 1);
        assert!(second.is_empty());
        let session = engine.snapshot().user_session.expect("expected a session");
        assert_eq!(session.started_at_continuous_ms, 1_000);
    }

    #[test]
    fn user_sessions_expose_their_identity_and_wall_clock_deadline() {
        let mut engine = PhinEngine::new();

        engine.start_user_session(3_600, 1_000, 1_796_516_640_000);

        let session = engine.snapshot().user_session.expect("expected a session");
        assert_eq!(session.session_id, "user-1");
        assert_eq!(session.ends_at_unix_ms, 1_796_520_240_000);
    }

    #[test]
    fn version_matches_package_version() {
        assert_eq!(version(), env!("CARGO_PKG_VERSION"));
    }
}
