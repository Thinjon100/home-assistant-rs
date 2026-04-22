use async_trait::async_trait;
use serde_json::Value;
use tokio::sync::broadcast;

use crate::api::types::HaCommand;
use crate::transport::HaResult;
use crate::transport::types::protocol::WSEvent;

#[async_trait]
pub trait HaWsTransport: Send + Sync {
    async fn send_command(&self, command: &HaCommand) -> HaResult<(u64, Value)>;
    async fn attach_subscription(
        &self,
        id: u64,
        raw_json: String,
        sender: broadcast::Sender<WSEvent>,
    ) -> HaResult<()>;
    async fn detach_subscription(&self, id: u64) -> HaResult<()>;
}

#[async_trait]
pub trait HaRestTransport: Send + Sync {
    async fn get(&self, path: &str) -> HaResult<String>;
    async fn post(&self, path: &str, body: &str) -> HaResult<String>;
}
