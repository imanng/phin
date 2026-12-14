#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionLifecycleState {
    Idle,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EngineSnapshot {
    pub lifecycle: SessionLifecycleState,
}

impl Default for EngineSnapshot {
    fn default() -> Self {
        Self {
            lifecycle: SessionLifecycleState::Idle,
        }
    }
}

#[derive(Debug, Default)]
pub struct PhinEngine {
    snapshot: EngineSnapshot,
}

impl PhinEngine {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn snapshot(&self) -> EngineSnapshot {
        self.snapshot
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
    fn version_matches_package_version() {
        assert_eq!(version(), env!("CARGO_PKG_VERSION"));
    }
}
