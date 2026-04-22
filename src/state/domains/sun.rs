use chrono::{DateTime, Utc};
use serde_json::Value;
use std::fmt;

use crate::state::error::HaStateResult;
use super::domain::{DomainEntity, TryFromAttributes};

/// Represents the state of the sun entity.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SunState {
    /// The sun is above the horizon (Daylight).
    AboveHorizon,
    /// The sun is below the horizon (Nighttime).
    BelowHorizon,
    /// The sun state is unknown.
    Unknown(String),
}

impl From<&str> for SunState {
    fn from(s: &str) -> Self {
        match s {
            "above_horizon" => Self::AboveHorizon,
            "below_horizon" => Self::BelowHorizon,
            _ => Self::Unknown(s.to_string()),
        }
    }
}

/// Attributes of the sun entity.
#[derive(Clone)]
pub struct SunAttributes {
    /// Time of the next dawn.
    pub next_dawn: Option<DateTime<Utc>>,
    /// Time of the next dusk.
    pub next_dusk: Option<DateTime<Utc>>,
    /// Time of the next solar midnight.
    pub next_midnight: Option<DateTime<Utc>>,
    /// Time of the next solar noon.
    pub next_noon: Option<DateTime<Utc>>,
    /// Time of the next sunrise.
    pub next_rising: Option<DateTime<Utc>>,
    /// Time of the next sunset.
    pub next_setting: Option<DateTime<Utc>>,
    /// The sun's elevation in degrees (-90.0 to 90.0).
    pub elevation: Option<f64>,
    /// The sun's azimuth in degrees (0.0 to 360.0).
    pub azimuth: Option<f64>,
    /// Whether the sun is currently rising.
    pub rising: Option<bool>,
    /// Human-readable name.
    pub friendly_name: Option<String>,
}

impl TryFromAttributes for SunAttributes {
    const EXPECTED_DOMAIN: &'static str = "sun";
    type State = SunState;

    fn try_from_state(state: &str) -> HaStateResult<Self::State> {
        Ok(SunState::from(state))
    }

    fn try_from_value(attributes: &Value) -> HaStateResult<Self> {
        let next_dawn = parse_datetime!(attributes, next_dawn);
        let next_dusk = parse_datetime!(attributes, next_dusk);
        let next_midnight = parse_datetime!(attributes, next_midnight);
        let next_noon = parse_datetime!(attributes, next_noon);
        let next_rising = parse_datetime!(attributes, next_rising);
        let next_setting = parse_datetime!(attributes, next_setting);

        let elevation = parse_f64!(attributes, elevation);
        let azimuth = parse_f64!(attributes, azimuth);
        let rising = attributes.get("rising").and_then(|v| v.as_bool());
        let friendly_name = parse_string!(attributes, friendly_name);

        Ok(Self {
            next_dawn,
            next_dusk,
            next_midnight,
            next_noon,
            next_rising,
            next_setting,
            elevation,
            azimuth,
            rising,
            friendly_name,
        })
    }
}

impl fmt::Debug for SunAttributes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut builder = f.debug_struct("SunAttributes");

        debug_option!(builder, self, next_dawn);
        debug_option!(builder, self, next_dusk);
        debug_option!(builder, self, next_midnight);
        debug_option!(builder, self, next_noon);
        debug_option!(builder, self, next_rising);
        debug_option!(builder, self, next_setting);
        debug_option!(builder, self, elevation);
        debug_option!(builder, self, azimuth);
        debug_option!(builder, self, rising);
        debug_option!(builder, self, friendly_name);

        builder.finish()
    }
}

/// A type alias for the sun entity.
pub type SunEntity = DomainEntity<SunAttributes>;

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_parse_sun_attributes() {
        let attributes = json!({
            "next_dawn": "2026-03-19T13:05:19.763009+00:00",
            "next_dusk": "2026-03-19T02:06:35.490190+00:00",
            "next_midnight": "2026-03-19T07:36:03+00:00",
            "next_noon": "2026-03-18T19:36:35+00:00",
            "next_rising": "2026-03-19T13:31:16.218804+00:00",
            "next_setting": "2026-03-19T01:40:36.672894+00:00",
            "elevation": 45.96,
            "azimuth": 135.42,
            "rising": true,
            "friendly_name": "Sun"
        });

        let sun_attrs = SunAttributes::try_from_value(&attributes).unwrap();

        assert_eq!(sun_attrs.elevation, Some(45.96));
        assert_eq!(sun_attrs.azimuth, Some(135.42));
        assert_eq!(sun_attrs.rising, Some(true));
        assert_eq!(sun_attrs.friendly_name, Some("Sun".to_string()));

        // Check if datetimes are parsed correctly
        assert!(sun_attrs.next_dawn.is_some());
        assert_eq!(sun_attrs.next_dawn.unwrap().to_rfc3339(), "2026-03-19T13:05:19.763009+00:00");
    }
}
