use serde_json::Value;
use std::fmt;

use crate::state::error::HaStateResult;

use super::domain::{DomainEntity, TryFromAttributes};

/// Represents the state of a sensor entity.
///
/// Sensors in Home Assistant can be either numeric (e.g., temperature)
/// or string-based (e.g., a status message or enum value).
#[derive(Debug, Clone, PartialEq)]
pub enum SensorState {
    /// A numeric sensor value.
    Numeric(f64),
    /// A string-based sensor value.
    String(String),
}

impl fmt::Display for SensorState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Numeric(n) => write!(f, "{}", n),
            Self::String(s) => write!(f, "{}", s),
        }
    }
}

/// Represents the device class of a sensor.
///
/// Device classes are used by the UI to provide specialized icons and units.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SensorDeviceClass {
    /// The sensor measures temperature.
    Temperature,
    /// The sensor measures humidity.
    Humidity,
    /// The sensor measures pressure.
    Pressure,
    /// The sensor measures power (W).
    Power,
    /// The sensor measures energy (kWh).
    Energy,
    /// The sensor measures battery level (%).
    Battery,
    /// The sensor measures voltage (V).
    Voltage,
    /// The sensor measures current (A).
    Current,
    /// The sensor represents a timestamp.
    Timestamp,
    /// The sensor represents an enum value.
    Enum,
    /// The sensor measures illuminance (lx).
    Illuminance,
    /// Unknown or custom device class.
    Unknown(String),
}

impl From<&str> for SensorDeviceClass {
    fn from(s: &str) -> Self {
        match s {
            "temperature" => Self::Temperature,
            "humidity" => Self::Humidity,
            "pressure" => Self::Pressure,
            "power" => Self::Power,
            "energy" => Self::Energy,
            "battery" => Self::Battery,
            "voltage" => Self::Voltage,
            "current" => Self::Current,
            "timestamp" => Self::Timestamp,
            "illuminance" => Self::Illuminance,
            "enum" => Self::Enum,
            _ => Self::Unknown(s.to_string()),
        }
    }
}

/// Represents the state class of a sensor.
///
/// State classes are used for long-term statistics and energy dashboards.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SensorStateClass {
    /// The sensor value is a measurement (can go up and down).
    Measurement,
    /// The sensor value is a total (usually only goes up).
    Total,
    /// The sensor value is a total that only increases.
    TotalIncreasing,
    /// Unknown state class.
    Unknown(String),
}

impl From<&str> for SensorStateClass {
    fn from(s: &str) -> Self {
        match s {
            "measurement" => Self::Measurement,
            "total" => Self::Total,
            "total_increasing" => Self::TotalIncreasing,
            _ => Self::Unknown(s.to_string()),
        }
    }
}

/// Attributes of a sensor entity.
#[derive(Clone)]
pub struct SensorAttributes {
    /// Human-readable name.
    pub friendly_name: Option<String>,
    /// The device class of the sensor.
    pub device_class: Option<SensorDeviceClass>,
    /// The state class of the sensor (for statistics).
    pub state_class: Option<SensorStateClass>,
    /// Unit of measurement (e.g., "°C", "%").
    pub unit_of_measurement: Option<String>,
    /// Optional list of possible values (for enum sensors).
    pub options: Vec<String>,
}

impl TryFromAttributes for SensorAttributes {
    const EXPECTED_DOMAIN: &'static str = "sensor";

    type State = SensorState;

    fn try_from_state(state: &str) -> HaStateResult<Self::State> {
        if let Ok(val) = state.parse::<f64>() {
            Ok(SensorState::Numeric(val))
        } else {
            Ok(SensorState::String(state.to_string()))
        }
    }

    fn try_from_value(attributes: &Value) -> HaStateResult<Self> {
        let friendly_name = parse_string!(attributes, friendly_name);
        let device_class = parse_enum!(attributes, device_class);
        let state_class = parse_enum!(attributes, state_class);
        let unit_of_measurement = parse_string!(attributes, unit_of_measurement);
        let options = parse_string_vec!(attributes, options);

        Ok(Self {
            friendly_name,
            device_class,
            state_class,
            unit_of_measurement,
            options,
        })
    }
}

impl fmt::Debug for SensorAttributes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut builder = f.debug_struct("SensorAttributes");

        debug_option!(builder, self, friendly_name);
        debug_option!(builder, self, device_class);
        debug_option!(builder, self, state_class);
        debug_option!(builder, self, unit_of_measurement);
        debug_vec!(builder, self, options);

        builder.finish()
    }
}

/// A type alias for a sensor entity.
pub type SensorEntity = DomainEntity<SensorAttributes>;
