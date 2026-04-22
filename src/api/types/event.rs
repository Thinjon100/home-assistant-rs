use super::entity::{Context, HassEntity};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::fmt;

/// Represents an event from the Home Assistant event bus.
#[derive(Debug, Serialize, Deserialize, PartialEq, Clone)]
pub struct HassEvent {
    /// The data associated with the event.
    pub data: EventData,
    /// The type of event (e.g., "state_changed", "call_service").
    pub event_type: String,
    /// The time the event was fired.
    pub time_fired: DateTime<Utc>,
    /// The origin of the event (e.g., "LOCAL").
    pub origin: String,
    /// The context associated with the event.
    pub context: Context,
}

/// Data associated with a Home Assistant event.
#[derive(Debug, Serialize, Deserialize, PartialEq, Clone)]
pub struct EventData {
    /// The ID of the entity associated with the event, if any.
    pub entity_id: Option<String>,
    /// The new state of the entity (for "state_changed" events).
    pub new_state: Option<HassEntity>,
    /// The old state of the entity (for "state_changed" events).
    pub old_state: Option<HassEntity>,
    /// Any additional data fields associated with the event.
    #[serde(flatten)]
    pub extra: HashMap<String, Value>,
}

impl fmt::Display for HassEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "HassEvent {{\n")?;
        write!(f, "  event_type: {},\n", self.event_type)?;
        write!(f, "  data: {{\n")?;
        write!(f, "    entity_id: {:?},\n", self.data.entity_id)?;
        write!(f, "    new_state: {:?},\n", self.data.new_state)?;
        write!(f, "    old_state: {:?},\n", self.data.old_state)?;
        write!(f, "  }},\n")?;
        write!(f, "  origin: {},\n", self.origin)?;
        write!(f, "  time_fired: {},\n", self.time_fired)?;
        write!(f, "  context: {:?},\n", self.context)?;
        write!(f, "}}")?;
        Ok(())
    }
}
