use serde_json::Value;
use tokio::sync::{broadcast, oneshot};

use crate::transport::error::HaResult;
use crate::transport::types::protocol::WSEvent;

/// The connection state exposed to the outside world
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HaConnectionState {
    /// Disconnected state.
    Disconnected,
    /// Connecting state.
    Connecting,
    /// Authenticating state.
    Authenticating,
    /// Connected state.
    Connected,
}

/// For one-off RPC calls (call_service, get_config, etc.)
pub(crate) struct TrackedCommand {
    pub id: u64,
    pub raw_json: String,
    pub response_channel: oneshot::Sender<HaResult<Value>>,
}

/// For persistent event streams (subscribe_events, subscribe_trigger, etc.)
pub(crate) struct TrackedSubscription {
    pub id: u64,
    pub raw_json: String,
    pub event_sender: broadcast::Sender<WSEvent>,
}

/// Control messages sent from the Client to the Engine
pub(crate) enum TransportControl {
    /// Send a one-off command and wait for a result
    Command(TrackedCommand),
    /// Register a persistent subscription
    Subscribe(TrackedSubscription),
    /// Stop tracking a subscription
    Unsubscribe(u64),
}
