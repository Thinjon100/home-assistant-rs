use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fmt;

/// Represents a single entity state in Home Assistant.
#[derive(Debug, Serialize, Deserialize, PartialEq, Clone)]
pub struct HassEntity {
    /// The unique identifier of the entity (e.g., "light.living_room").
    pub entity_id: String,
    /// The current state of the entity (e.g., "on", "off", or a numeric value).
    pub state: String,
    /// The time the entity state last changed in Home Assistant.
    pub last_changed: DateTime<Utc>,
    /// The time the entity state was last updated in Home Assistant.
    pub last_updated: DateTime<Utc>,
    /// Additional domain-specific attributes (e.g., brightness, temperature).
    pub attributes: Value,
    /// Transaction context associated with this state change.
    pub context: Option<Context>,
}

/// Context information for a Home Assistant event or state change.
#[derive(Debug, Serialize, Deserialize, PartialEq, Clone)]
pub struct Context {
    /// Unique ID for this context.
    pub id: String,
    /// The ID of the parent context, if any.
    pub parent_id: Option<String>,
    /// The ID of the user who triggered the event, if any.
    pub user_id: Option<String>,
}

impl fmt::Display for HassEntity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "HassEntity {{\n")?;
        write!(f, "  entity_id: {},\n", self.entity_id)?;
        write!(f, "  state: {},\n", self.state)?;
        write!(f, "  last_changed: {},\n", self.last_changed)?;
        write!(f, "  last_updated: {},\n", self.last_updated)?;
        write!(f, "  attributes: {:?},\n", self.attributes)?;
        write!(f, "  context: {:?},\n", self.context)?;
        write!(f, "}}")?;
        Ok(())
    }
}
