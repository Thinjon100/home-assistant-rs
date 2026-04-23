use serde_json::Value;
use std::fmt;

use super::domain::{DomainEntity, TryFromAttributes};
use crate::state::error::HaStateResult;

/// State of a binary sensor entity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinarySensorState {
    /// The binary sensor is on.
    On,
    /// The binary sensor is off.
    Off,
}

impl From<&str> for BinarySensorState {
    fn from(s: &str) -> Self {
        match s {
            "on" => Self::On,
            _ => Self::Off,
        }
    }
}

/// Binary Sensor Device Class.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BinarySensorDeviceClass {
    /// The device is a battery.
    Battery,
    /// The device is detecting battery charging.
    BatteryCharging,
    /// The device is a carbon monoxide detector.
    CarbonMonoxide,
    /// The device detects cold.
    Cold,
    /// The device is handling connectivity.
    Connectivity,
    /// The device is a door.
    Door,
    /// The device is a garage door.
    GarageDoor,
    /// The device is a gas detector.
    Gas,
    /// The device is handling heat.
    Heat,
    /// The device is a light.
    Light,
    /// The device is a lock.
    Lock,
    /// The device is a moisture sensor.
    Moisture,
    /// The device is a motion detector.
    Motion,
    /// The device detects moving.
    Moving,
    /// The device is occupied.
    Occupancy,
    /// The device is opening.
    Opening,
    /// The device is a plug.
    Plug,
    /// The device is handling power.
    Power,
    /// The device is a presence sensor.
    Presence,
    /// The device is a problem sensor.
    Problem,
    /// The device detects something running.
    Running,
    /// The device is a safety sensor
    Safety,
    /// The device is a smoke detector
    Smoke,
    /// The device detects sound
    Sound,
    /// The device detects tampering
    Tamper,
    /// The device detects an update available
    Update,
    /// The device detects vibration
    Vibration,
    /// The device is a window
    Window,
    /// The device is of an unknown type
    Unknown(String),
}

impl From<&str> for BinarySensorDeviceClass {
    fn from(s: &str) -> Self {
        match s {
            "battery" => Self::Battery,
            "battery_charging" => Self::BatteryCharging,
            "carbon_monoxide" => Self::CarbonMonoxide,
            "cold" => Self::Cold,
            "connectivity" => Self::Connectivity,
            "door" => Self::Door,
            "garage_door" => Self::GarageDoor,
            "gas" => Self::Gas,
            "heat" => Self::Heat,
            "light" => Self::Light,
            "lock" => Self::Lock,
            "moisture" => Self::Moisture,
            "motion" => Self::Motion,
            "moving" => Self::Moving,
            "occupancy" => Self::Occupancy,
            "opening" => Self::Opening,
            "plug" => Self::Plug,
            "power" => Self::Power,
            "presence" => Self::Presence,
            "problem" => Self::Problem,
            "running" => Self::Running,
            "safety" => Self::Safety,
            "smoke" => Self::Smoke,
            "sound" => Self::Sound,
            "tamper" => Self::Tamper,
            "update" => Self::Update,
            "vibration" => Self::Vibration,
            "window" => Self::Window,
            _ => Self::Unknown(s.to_string()),
        }
    }
}

/// Attributes of a binary sensor entity.
#[derive(Clone, PartialEq)]
pub struct BinarySensorAttributes {
    /// The friendly name of the entity.
    pub friendly_name: Option<String>,
    /// The device class of the entity.
    pub device_class: Option<BinarySensorDeviceClass>,
}

impl Default for BinarySensorAttributes {
    fn default() -> Self {
        Self {
            friendly_name: None,
            device_class: None,
        }
    }
}

impl TryFromAttributes for BinarySensorAttributes {
    const EXPECTED_DOMAIN: &'static str = "binary_sensor";
    type State = BinarySensorState;

    fn try_from_state(state: &str) -> HaStateResult<Self::State> {
        Ok(BinarySensorState::from(state))
    }

    fn try_from_value(attributes: &Value) -> HaStateResult<Self> {
        let friendly_name = parse_string!(attributes, friendly_name);
        let device_class = parse_enum!(attributes, device_class);

        Ok(Self {
            friendly_name,
            device_class,
        })
    }
}

impl fmt::Debug for BinarySensorAttributes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut builder = f.debug_struct("BinarySensorAttributes");
        debug_option!(builder, self, friendly_name);
        debug_option!(builder, self, device_class);
        builder.finish()
    }
}

/// A type alias for a binary sensor entity.
pub type BinarySensorEntity = DomainEntity<BinarySensorAttributes>;

#[cfg(all(test, feature = "test-util"))]
mod tests {
    use super::*;
    use crate::test_utils::DomainTestHarness;
    use serde_json::json;

    #[test]
    fn test_binary_sensor_domain() {
        DomainTestHarness::<BinarySensorAttributes>::new()
            .test_state("on", BinarySensorState::On)
            .test_state("off", BinarySensorState::Off)
            .test_state("unknown", BinarySensorState::Off)
            .test_attributes(
                json!({
                    "friendly_name": "Motion Sensor",
                    "device_class": "motion"
                }),
                BinarySensorAttributes {
                    friendly_name: Some("Motion Sensor".to_string()),
                    device_class: Some(BinarySensorDeviceClass::Motion),
                },
            )
            .test_full_entity("binary_sensor.hallway_motion", "on", json!({}))
            .test_wrong_domain("sensor.hallway_motion");
    }
}
