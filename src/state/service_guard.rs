use async_trait::async_trait;
use std::sync::Arc;

/// The outcome of a [`ServiceGuard`] check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ServiceGuardOutcome {
    /// The service call is allowed to proceed.
    Allow,
    /// The service call should be silently skipped (returns `Ok(())`).
    SilentSkip,
    /// The service call is denied (returns an error).
    Deny(String),
}

/// A trait for intercepting and guarding service calls.
#[async_trait]
pub trait ServiceGuard: Send + Sync {
    /// Checks if a service call should be allowed to proceed.
    async fn check(&self, domain: &str, service: &str) -> ServiceGuardOutcome;
}

/// A collection of [`ServiceGuard`]s that are checked in sequence.
pub struct ServiceGuardCollection {
    guards: Vec<Arc<dyn ServiceGuard>>,
}

impl ServiceGuardCollection {
    /// Creates a new empty guard collection.
    pub fn new() -> Self {
        Self { guards: Vec::new() }
    }

    /// Adds a guard to the collection.
    pub fn add(mut self, guard: Arc<dyn ServiceGuard>) -> Self {
        self.guards.push(guard);
        self
    }
}

impl Default for ServiceGuardCollection {
    fn default() -> Self {
        Self::new()
    }
}

impl From<Vec<Arc<dyn ServiceGuard>>> for ServiceGuardCollection {
    fn from(guards: Vec<Arc<dyn ServiceGuard>>) -> Self {
        Self { guards }
    }
}

#[async_trait]
impl ServiceGuard for ServiceGuardCollection {
    /// Checks through successive guards to determine a collective outcome
    ///
    /// If any guard returns `Deny`, the result is immediately returned.
    /// If any guard returns `SilentSkip`, the result is `SilentSkip` unless a later guard returns `Deny`.
    /// If all guards return `Allow`, the result is `Allow`.
    async fn check(&self, domain: &str, service: &str) -> ServiceGuardOutcome {
        let mut final_outcome = ServiceGuardOutcome::Allow;

        for guard in &self.guards {
            match guard.check(domain, service).await {
                ServiceGuardOutcome::Deny(reason) => return ServiceGuardOutcome::Deny(reason),
                ServiceGuardOutcome::SilentSkip => {
                    final_outcome = ServiceGuardOutcome::SilentSkip;
                }
                ServiceGuardOutcome::Allow => {}
            }
        }

        final_outcome
    }
}
