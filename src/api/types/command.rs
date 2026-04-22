use serde::Serialize;
use serde_json::Value;

/// Commands that can be sent to Home Assistant over the WebSocket connection.
#[derive(Debug, Serialize)]
#[serde(tag = "type")]
#[serde(rename_all = "snake_case")]
pub enum HaCommand {
    /// Fires an event to the Home Assistant event bus.
    FireEvent {
        /// The name of the event type to fire.
        event_type: String,
        /// Optional data associated with the event.
        #[serde(skip_serializing_if = "Option::is_none")]
        event_data: Option<Value>,
    },

    /// Requests the current server configuration.
    GetConfig,

    /// Requests the list of configured panels.
    GetPanels,

    /// Requests the current state of all entities.
    GetStates,

    /// Requests the list of available services.
    GetServices,

    /// Subscribes to events on the Home Assistant event bus.
    SubscribeEvents {
        /// The type of events to subscribe to (e.g., "state_changed").
        event_type: String,
    },

    /// Unsubscribes from a previously established event subscription.
    UnsubscribeEvents {
        /// The ID of the subscription to cancel.
        subscription: u64,
    },

    /// Calls a service in Home Assistant.
    CallService {
        /// The domain of the service (e.g., "light").
        domain: String,
        /// The service name (e.g., "turn_on").
        service: String,
        /// Optional data for the service call.
        #[serde(skip_serializing_if = "Option::is_none")]
        service_data: Option<Value>,
        /// Optional target for the service call (e.g., entity IDs, area IDs).
        #[serde(skip_serializing_if = "Option::is_none")]
        target: Option<Value>,
        /// Whether to return a response from the service call.
        #[serde(skip_serializing_if = "Option::is_none")]
        return_response: Option<bool>,
    },
}
