/// REST client for Home Assistant.
pub mod client;

/// Engine for handling Home Assistant communication.
pub mod engine;

/// Errors for Home Assistant engine.
pub mod error;

/// Types for Home Assistant communication.
pub mod types;

pub use crate::config::HaConfig;
pub use client::{HaRestClient, HaWsClient};
pub use error::{HaEngineError, HaResult};
