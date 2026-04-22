use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{
    api::types::HassEntity,
    state::error::{CacheLayerError, HaStateResult},
};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DomainEntity<T: TryFromAttributes> {
    pub entity_id: String,
    pub state: T::State,
    pub last_changed: DateTime<Utc>,
    pub last_updated: DateTime<Utc>,
    pub attributes: T,
}

pub trait TryFromAttributes: Sized {
    /// Forces implementations to declare their domain (e.g., "light", "sensor")
    const EXPECTED_DOMAIN: &'static str;

    /// The type used for the entity's state (e.g., String, f64, or a custom Enum)
    type State: Clone + std::fmt::Debug;

    /// Parses the raw string state from Home Assistant into the typed State
    fn try_from_state(state: &str) -> HaStateResult<Self::State>;

    /// Parses the JSON attributes from Home Assistant into the Attributes struct
    fn try_from_value(attributes: &Value) -> HaStateResult<Self>;
}

impl<T> DomainEntity<T>
where
    T: TryFromAttributes,
{
    pub fn from_hass_entity(entity: HassEntity) -> HaStateResult<Self> {
        // 1. Domain Check
        let entity_domain = entity.entity_id.split('.').next().unwrap_or("");
        if entity_domain != T::EXPECTED_DOMAIN {
            return Err(CacheLayerError::WrongDomain {
                expected: T::EXPECTED_DOMAIN.to_string(),
                actual: entity_domain.to_string(),
            });
        }

        // 2. State Parsing
        let state = T::try_from_state(&entity.state)?;

        // 3. Attribute Parsing
        let attributes = T::try_from_value(&entity.attributes)?;

        Ok(DomainEntity {
            entity_id: entity.entity_id,
            state,
            last_changed: entity.last_changed,
            last_updated: entity.last_updated,
            attributes,
        })
    }
}
