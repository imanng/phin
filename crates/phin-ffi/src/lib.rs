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

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Record)]
pub struct UserSessionSnapshot {
    pub started_at_continuous_ms: u64,
    pub ends_at_continuous_ms: u64,
}

impl From<phin_core::UserSessionSnapshot> for UserSessionSnapshot {
    fn from(value: phin_core::UserSessionSnapshot) -> Self {
        Self {
            started_at_continuous_ms: value.started_at_continuous_ms,
            ends_at_continuous_ms: value.ends_at_continuous_ms,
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

#[derive(Debug, uniffi::Object)]
pub struct PhinEngineBridge {
    engine: Mutex<phin_core::PhinEngine>,
}

#[uniffi::export]
impl PhinEngineBridge {
    #[uniffi::constructor]
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            engine: Mutex::new(phin_core::PhinEngine::new()),
        })
    }

    pub fn start_user_session(&self, duration_seconds: u64, now: u64) -> Vec<EngineEffect> {
        self.engine()
            .start_user_session(duration_seconds, now)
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
}

impl PhinEngineBridge {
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
    fn bridge_exposes_engine_commands_and_snapshots() {
        let engine = PhinEngineBridge::new();

        let effects = engine.start_user_session(3_600, 1_000);

        assert!(matches!(
            effects.first(),
            Some(EngineEffect::CreateIdleSleepAssertion { .. })
        ));
        assert_eq!(engine.snapshot().lifecycle, SessionLifecycleState::Starting);
    }
}
