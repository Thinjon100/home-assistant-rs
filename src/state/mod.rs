/// Module for caching entity states.
pub mod cached_entity;
/// Module for domain-specific entity logic.
pub mod domains;
/// Module for entity watching.
pub mod entity_watcher;
/// Module for errors.
pub mod error;
/// Module for service guards.
pub mod service_guard;
/// Module for service routing.
pub mod service_router;
/// Module for smart home cache.
pub mod smart_home_cache;
/// Module for targets.
pub mod target;
/// Module for virtual state registry.
pub mod vsr;

pub use service_guard::{ServiceGuard, ServiceGuardCollection, ServiceGuardOutcome};
pub use service_router::ServiceRouter;
pub use vsr::{VirtualStateRegistry, VsrKey};
