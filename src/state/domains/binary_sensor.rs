use serde_json::Value;
use std::fmt;

use super::domain::{DomainEntity, TryFromAttributes};
use crate::state::error::HaStateResult;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinarySensorState {
    On,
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BinarySensorDeviceClass {
    Battery,
    BatteryCharging,
    CarbonMonoxide,
    Cold,
    Connectivity,
    Door,
    GarageDoor,
    Gas,
    Heat,
    Light,
    Lock,
    Moisture,
    Motion,
    Moving,
    Occupancy,
    Opening,
    Plug,
    Power,
    Presence,
    Problem,
    Running,
    Safety,
    Smoke,
    Sound,
    Tamper,
    Update,
    Vibration,
    Window,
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

#[derive(Clone)]
pub struct BinarySensorAttributes {
    pub friendly_name: Option<String>,
    pub device_class: Option<BinarySensorDeviceClass>,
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

pub type BinarySensorEntity = DomainEntity<BinarySensorAttributes>;
