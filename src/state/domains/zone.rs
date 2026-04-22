use serde_json::Value;
use std::fmt;

use crate::state::error::{CacheLayerError, HaStateResult};
use super::domain::{DomainEntity, TryFromAttributes};

/// Attributes of a zone entity.
#[derive(Clone)]
pub struct ZoneAttributes {
    /// Human-readable name.
    pub friendly_name: Option<String>,
    /// Latitude of the zone center.
    pub latitude: Option<f64>,
    /// Longitude of the zone center.
    pub longitude: Option<f64>,
    /// Radius of the zone in meters.
    pub radius: Option<f64>,
    /// List of persons currently in the zone.
    pub persons: Vec<String>,
    /// If `true`, the zone is not shown on the map.
    pub passive: Option<bool>,
}

impl TryFromAttributes for ZoneAttributes {
    const EXPECTED_DOMAIN: &'static str = "zone";
    type State = u32; // Number of persons in the zone

    fn try_from_state(state: &str) -> HaStateResult<Self::State> {
        state.parse::<u32>().map_err(|_| CacheLayerError::InvalidState(state.to_string()))
    }

    fn try_from_value(attributes: &Value) -> HaStateResult<Self> {
        let friendly_name = parse_string!(attributes, friendly_name);
        let latitude = parse_f64!(attributes, latitude);
        let longitude = parse_f64!(attributes, longitude);
        let radius = parse_f64!(attributes, radius);
        let persons = parse_string_vec!(attributes, persons);
        let passive = attributes.get("passive").and_then(|v| v.as_bool());

        Ok(Self {
            friendly_name,
            latitude,
            longitude,
            radius,
            persons,
            passive,
        })
    }
}

impl fmt::Debug for ZoneAttributes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut builder = f.debug_struct("ZoneAttributes");
        debug_option!(builder, self, friendly_name);
        debug_option!(builder, self, latitude);
        debug_option!(builder, self, longitude);
        debug_option!(builder, self, radius);
        debug_vec!(builder, self, persons);
        debug_option!(builder, self, passive);
        builder.finish()
    }
}

/// A type alias for a zone entity.
pub type ZoneEntity = DomainEntity<ZoneAttributes>;
