use serde_json::Value;
use std::fmt;

use super::domain::{DomainEntity, TryFromAttributes};
use crate::state::error::HaStateResult;

/// Represents the state of a person entity.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PersonState {
    /// The person is at home.
    Home,
    /// The person is away from home.
    NotHome,
    /// The person is at a specific zone or has an unknown state.
    Unknown(String),
}

impl From<&str> for PersonState {
    fn from(s: &str) -> Self {
        match s {
            "home" => Self::Home,
            "not_home" | "away" => Self::NotHome,
            _ => Self::Unknown(s.to_string()),
        }
    }
}

/// Attributes of a person entity.
#[derive(Clone)]
pub struct PersonAttributes {
    /// Human-readable name.
    pub friendly_name: Option<String>,
    /// Unique identifier for the Home Assistant user.
    pub user_id: Option<String>,
    /// List of device trackers used to determine location.
    pub device_trackers: Vec<String>,
    /// URL to the person's profile picture.
    pub picture: Option<String>,
    /// Accuracy of the GPS coordinates in meters.
    pub gps_accuracy: Option<f64>,
    /// Latitude coordinate.
    pub latitude: Option<f64>,
    /// Longitude coordinate.
    pub longitude: Option<f64>,
    /// The tracker that currently provides the location.
    pub source: Option<String>,
}

impl TryFromAttributes for PersonAttributes {
    const EXPECTED_DOMAIN: &'static str = "person";
    type State = PersonState;

    fn try_from_state(state: &str) -> HaStateResult<Self::State> {
        Ok(PersonState::from(state))
    }

    fn try_from_value(attributes: &Value) -> HaStateResult<Self> {
        let friendly_name = parse_string!(attributes, friendly_name);
        let user_id = parse_string!(attributes, user_id);
        let device_trackers = parse_string_vec!(attributes, device_trackers);
        let picture = parse_string!(attributes, picture);
        let gps_accuracy = parse_f64!(attributes, gps_accuracy);
        let latitude = parse_f64!(attributes, latitude);
        let longitude = parse_f64!(attributes, longitude);
        let source = parse_string!(attributes, source);

        Ok(Self {
            friendly_name,
            user_id,
            device_trackers,
            picture,
            gps_accuracy,
            latitude,
            longitude,
            source,
        })
    }
}

impl fmt::Debug for PersonAttributes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut builder = f.debug_struct("PersonAttributes");
        debug_option!(builder, self, friendly_name);
        debug_option!(builder, self, user_id);
        debug_vec!(builder, self, device_trackers);
        debug_option!(builder, self, picture);
        debug_option!(builder, self, gps_accuracy);
        debug_option!(builder, self, latitude);
        debug_option!(builder, self, longitude);
        debug_option!(builder, self, source);
        builder.finish()
    }
}

/// A type alias for a person entity.
pub type PersonEntity = DomainEntity<PersonAttributes>;
