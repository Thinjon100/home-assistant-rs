use async_trait::async_trait;
use serde_json::Value;
use tokio::sync::broadcast;

use crate::api::types::HaCommand;
use crate::transport::HaResult;
use crate::transport::types::protocol::WSEvent;

/// Trait for WebSocket communication with Home Assistant.
///
/// This abstraction allows mocking the WebSocket connection for unit tests.
#[async_trait]
pub trait HaWsTransport: Send + Sync {
    /// Sends a command and returns the unique ID and raw response.
    async fn send_command(&self, command: &HaCommand) -> HaResult<(u64, Value)>;

    /// Attaches a broadcast sender to a subscription ID to receive events.
    async fn attach_subscription(
        &self,
        id: u64,
        raw_json: String,
        sender: broadcast::Sender<WSEvent>,
    ) -> HaResult<()>;

    /// Detaches a subscription and stops routing events for the ID.
    async fn detach_subscription(&self, id: u64) -> HaResult<()>;
}

/// Trait for REST communication with Home Assistant.
///
/// This abstraction allows mocking the HTTP client for unit tests.
#[async_trait]
pub trait HaRestTransport: Send + Sync {
    /// Performs a GET request.
    async fn get(&self, path: &str) -> HaResult<String>;

    /// Performs a POST request.
    async fn post(&self, path: &str, body: &str) -> HaResult<String>;
}
