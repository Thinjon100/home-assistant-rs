use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{
    api::types::HassEntity,
    state::error::{CacheLayerError, HaStateResult},
};

/// A generic wrapper that represents a strongly-typed entity for a specific domain.
///
/// This struct holds the core fields found in every Home Assistant entity, but uses
/// the `TryFromAttributes` trait to provide domain-specific typing for the `state`
/// and `attributes` fields.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DomainEntity<T: TryFromAttributes> {
    /// The unique identifier of the entity (e.g., "light.living_room").
    pub entity_id: String,
    /// The strongly-typed state of the entity (e.g., a `LightState` enum or a numeric value).
    pub state: T::State,
    /// The time the state last changed in Home Assistant.
    pub last_changed: DateTime<Utc>,
    /// The time the entity was last updated.
    pub last_updated: DateTime<Utc>,
    /// The strongly-typed attributes for this specific domain.
    pub attributes: T,
}

/// A trait for converting raw Home Assistant attributes and states into typed Rust structures.
///
/// Implementors of this trait define the "schema" for a specific domain (like Light or Climate).
pub trait TryFromAttributes: Sized {
    /// The domain prefix this implementation handles (e.g., "light", "sensor").
    const EXPECTED_DOMAIN: &'static str;

    /// The type used for the entity's state (e.g., a `String`, a `bool`, or a custom `Enum`).
    type State: Clone + std::fmt::Debug;

    /// Parses the raw string state from Home Assistant into the typed [`Self::State`].
    ///
    /// # Errors
    /// Returns a [`CacheLayerError`] if the string state cannot be parsed into the expected type.
    fn try_from_state(state: &str) -> HaStateResult<Self::State>;

    /// Parses the raw JSON attributes from Home Assistant into the strongly-typed attributes struct.
    ///
    /// # Errors
    /// Returns a [`CacheLayerError`] if the JSON fields do not match the expected schema.
    fn try_from_value(attributes: &Value) -> HaStateResult<Self>;
}

impl<T> DomainEntity<T>
where
    T: TryFromAttributes,
{
    /// Attempts to create a strongly-typed `DomainEntity` from a raw `HassEntity`.
    ///
    /// This method performs two levels of validation:
    /// 1. **Domain Validation**: Ensures the entity's ID starts with the expected domain prefix.
    /// 2. **Type Conversion**: Uses the trait methods to parse the state and attributes.
    ///
    /// # Errors
    ///
    /// Returns a [`CacheLayerError::WrongDomain`] if the domain doesn't match, or a
    /// parse error if the data is malformed.
    pub fn from_hass_entity(entity: HassEntity) -> HaStateResult<Self> {
        // 1. Domain Check
        Self::check_domain(&entity.entity_id)?;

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

    /// Checks if the given entity ID matches the expected domain for this type.
    ///
    /// # Errors
    /// Returns [`CacheLayerError::WrongDomain`] if the domain prefix doesn't match.
    pub fn check_domain(entity_id: &str) -> HaStateResult<()> {
        let entity_domain = entity_id.split('.').next().unwrap_or("");
        if entity_domain != T::EXPECTED_DOMAIN {
            return Err(CacheLayerError::WrongDomain {
                expected: T::EXPECTED_DOMAIN.to_string(),
                actual: entity_domain.to_string(),
            });
        }
        Ok(())
    }
}
