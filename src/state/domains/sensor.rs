use serde_json::Value;
use std::fmt;

use crate::state::error::HaStateResult;

use super::domain::{DomainEntity, TryFromAttributes};

#[derive(Debug, Clone, PartialEq)]
pub enum SensorState {
    Numeric(f64),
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SensorDeviceClass {
    Temperature,
    Humidity,
    Pressure,
    Power,
    Energy,
    Battery,
    Voltage,
    Current,
    Timestamp,
    Enum,
    Illuminance,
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SensorStateClass {
    Measurement,
    Total,
    TotalIncreasing,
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

#[derive(Clone)]
pub struct SensorAttributes {
    pub friendly_name: Option<String>,
    pub device_class: Option<SensorDeviceClass>,
    pub state_class: Option<SensorStateClass>,
    pub unit_of_measurement: Option<String>,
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

pub type SensorEntity = DomainEntity<SensorAttributes>;
