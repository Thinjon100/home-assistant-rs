use serde::Serialize;
use serde_json::Value;

#[derive(Debug, Serialize)]
#[serde(tag = "type")]
#[serde(rename_all = "snake_case")]
pub enum HaCommand {
    // Serializes to: {"type": "fire_event", "event_type": "state_changed", "event_data": {"entity_id": "light.living_room_light", "old_state": {...}, "new_state": {...}}}
    FireEvent {
        event_type: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        event_data: Option<Value>,
    },

    // Serializes to: {"type": "get_config"}
    GetConfig,

    // Serializes to: {"type": "get_panels"}
    GetPanels,

    // Serializes to: {"type": "get_states"}
    GetStates,

    // Serializes to: {"type": "get_services"}
    GetServices,

    // Serializes to: {"type": "subscribe_events", "event_type": "state_changed"}
    SubscribeEvents {
        event_type: String,
    },

    // Serializes to: {"type": "unsubscribe_events", "subscription": 12345}
    UnsubscribeEvents {
        subscription: u64,
    },

    // Serializes to: {"type": "call_service", "domain": "light", "service": "turn_on", ...}
    CallService {
        domain: String,
        service: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        service_data: Option<Value>,
        #[serde(skip_serializing_if = "Option::is_none")]
        target: Option<Value>,
        #[serde(skip_serializing_if = "Option::is_none")]
        return_response: Option<bool>,
    },
}
