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
pub mod macros;
pub mod api;
pub mod config;
pub mod state;
pub mod telemetry;
pub mod transport;
pub mod utils;
pub mod test_utils;

pub use config::HaConfig;
pub use transport::client::{HaWsClient, HaRestClient};
pub use api::api::HaApi;
pub use state::vsr::{VirtualStateRegistry, VsrKey};

// Re-export dependencies for use in macros
#[doc(hidden)]
pub use async_stream;
#[doc(hidden)]
pub use futures;
#[doc(hidden)]
pub use tokio;
#[doc(hidden)]
pub use chrono;
