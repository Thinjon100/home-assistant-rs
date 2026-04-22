use tokio::sync::broadcast;
use tokio::sync::broadcast::error::RecvError;

use crate::api::error::{HaApiError, HaApiResult};
use crate::api::types::HassEvent;
use crate::transport::types::protocol::WSEvent;

/// A specialized receiver for Home Assistant events.
///
/// This wraps a broadcast receiver and automatically deserializes the incoming
/// WebSocket messages into strongly-typed `HassEvent` objects.
pub struct HaEventReceiver {
    inner: broadcast::Receiver<WSEvent>,
}

impl HaEventReceiver {
    /// Creates a new `HaEventReceiver` from a raw broadcast receiver.
    pub fn new(receiver: broadcast::Receiver<WSEvent>) -> Self {
        Self { inner: receiver }
    }

    /// The caller awaits this method, completely unaware of the translation happening!
    pub async fn recv(&mut self) -> HaApiResult<HassEvent> {
        loop {
            match self.inner.recv().await {
                Ok(ws_event) => {
                    let hass_event: HassEvent = serde_json::from_value(ws_event.event)?;
                    return Ok(hass_event);
                }
                Err(RecvError::Closed) => {
                    return Err(HaApiError::Transport(
                        crate::transport::HaEngineError::ProtocolError(
                            "Event stream closed by engine".into(),
                        ),
                    ));
                }
                Err(RecvError::Lagged(skipped)) => {
                    tracing::warn!("Automation was too slow! Skipped {} events.", skipped);
                    continue;
                }
            }
        }
    }
}
