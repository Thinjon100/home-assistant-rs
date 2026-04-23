#![warn(missing_docs)]
//! # home-assistant-rs
//!
//! A resilient, asynchronous Home Assistant client library for Rust.
//!
//! This crate provides a high-level API for interacting with Home Assistant via WebSockets
//! and REST. It handles authentication, connection management, and state caching automatically.
//!
//! ## Core Components
//!
//! - [`HaApi`]: The main entry point for high-level API operations.
//! - [`VirtualStateRegistry`]: A type-safe, reactive store for global state.
//! - [`HaWsClient`]: Lower-level WebSocket client for fine-grained control.
//! - [`HaConfig`]: Configuration for connecting to Home Assistant.

#[macro_use]
#[doc(hidden)]
pub mod macros;
/// API module.
pub mod api;
/// Config module.
pub mod config;
/// State module.
pub mod state;
/// Telemetry module.
pub mod telemetry;
/// Test utilities module (requires test-util feature).
#[cfg(feature = "test-util")]
pub mod test_utils;
/// Transport module.
pub mod transport;
/// Utils module.
pub mod utils;

pub use api::api::HaApi;
pub use config::HaConfig;
pub use state::vsr::{VirtualStateRegistry, VsrKey};
pub use transport::client::{HaRestClient, HaWsClient};

// Re-export dependencies for use in macros
#[doc(hidden)]
pub use async_stream;
#[doc(hidden)]
pub use chrono;
#[doc(hidden)]
pub use futures;
#[doc(hidden)]
pub use tokio;
