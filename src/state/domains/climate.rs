use serde_json::{Value, json};
use std::fmt;

use crate::state::{error::HaStateResult, target::HaServiceTarget};
use function_name::named;

use super::domain::{DomainEntity, TryFromAttributes};

/// HVAC operation mode.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HvacMode {
    /// Off
    Off,
    /// Heating
    Heat,
    /// Cooling
    Cool,
    /// Heating and Cooling (range)
    HeatCool,
    /// Automatic
    Auto,
    /// De-humidifier
    Dry,
    /// Air-circulation
    FanOnly,
    /// Unknown
    Unknown(String),
}

impl From<&str> for HvacMode {
    fn from(s: &str) -> Self {
        match s {
            "off" => Self::Off,
            "heat" => Self::Heat,
            "cool" => Self::Cool,
            "heat_cool" => Self::HeatCool,
            "auto" => Self::Auto,
            "dry" => Self::Dry,
            "fan_only" => Self::FanOnly,
            _ => Self::Unknown(s.to_string()),
        }
    }
}

impl HvacMode {
    /// Returns the string representation of the HVAC mode.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Off => "off",
            Self::Heat => "heat",
            Self::Cool => "cool",
            Self::HeatCool => "heat_cool",
            Self::Auto => "auto",
            Self::Dry => "dry",
            Self::FanOnly => "fan_only",
            Self::Unknown(s) => s.as_str(),
        }
    }
}

impl fmt::Display for HvacMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

/// Current HVAC operation action
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HvacAction {
    /// Off
    Off,
    /// Heating
    Heating,
    /// Cooling
    Cooling,
    /// Drying
    Drying,
    /// Idle
    Idle,
    /// Fan only
    Fan,
    /// Unknown
    Unknown(String),
}

impl From<&str> for HvacAction {
    fn from(s: &str) -> Self {
        match s {
            "off" => Self::Off,
            "heating" => Self::Heating,
            "cooling" => Self::Cooling,
            "drying" => Self::Drying,
            "idle" => Self::Idle,
            "fan" => Self::Fan,
            _ => Self::Unknown(s.to_string()),
        }
    }
}

impl HvacAction {
    /// Returns the string representation of the HVAC action.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Off => "off",
            Self::Heating => "heating",
            Self::Cooling => "cooling",
            Self::Drying => "drying",
            Self::Idle => "idle",
            Self::Fan => "fan",
            Self::Unknown(s) => s.as_str(),
        }
    }
}

impl fmt::Display for HvacAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

define_features!(ClimateEntityFeature, ClimateAttributes, {
    /// Target temperature can be set.
    TARGET_TEMPERATURE = 1 => supports_target_temperature,
    /// Target temperature range can be set.
    TARGET_TEMPERATURE_RANGE = 2 => supports_target_temperature_range,
    /// Target humidity can be set.
    TARGET_HUMIDITY = 4 => supports_target_humidity,
    /// Fan mode can be set.
    FAN_MODE = 8 => supports_fan_mode,
    /// Preset mode can be set.
    PRESET_MODE = 16 => supports_preset_mode,
    /// Swing mode can be set.
    SWING_MODE = 32 => supports_swing_mode,
    /// Swing horizontal mode can be set.
    SWING_HORIZONTAL_MODE = 64 => supports_swing_horizontal_mode,
    /// Entity can be turned off via service call.
    TURN_OFF = 128 => supports_turn_off,
    /// Entity can be turned on via service call.
    TURN_ON = 256 => supports_turn_on,
});

/// Attributes of a climate entity.
#[derive(Clone, PartialEq)]
pub struct ClimateAttributes {
    /// Friendly name.
    pub friendly_name: Option<String>,
    /// Bit flags that represent the supported features of the climate entity.
    pub supported_features: ClimateEntityFeature,

    /// Current HVAC operation mode.
    pub hvac_mode: Option<HvacMode>,
    /// List of HVAC operation modes.
    pub hvac_modes: Vec<HvacMode>,
    /// Current HVAC operation action.
    pub hvac_action: Option<HvacAction>,

    // Temperature Settings
    /// Current temperature.
    pub current_temperature: Option<f64>,
    /// Target temperature.
    pub target_temperature: Option<f64>,
    /// Upper bound of target temperature range.
    pub target_temperature_high: Option<f64>,
    /// Lower bound of target temperature range.
    pub target_temperature_low: Option<f64>,
    /// Step size of target temperature.
    pub target_temperature_step: Option<f64>,
    /// Minimum temperature.
    pub min_temp: Option<f64>,
    /// Maximum temperature.
    pub max_temp: Option<f64>,

    // Humidity Settings
    /// Current humidity.
    pub current_humidity: Option<f64>,
    /// Target humidity.
    pub target_humidity: Option<f64>,
    /// Minimum humidity.
    pub min_humidity: Option<f64>,
    /// Maximum humidity.
    pub max_humidity: Option<f64>,
    /// Step size of target humidity.
    pub target_humidity_step: Option<f64>,

    // Operation Modes
    /// Current fan mode.
    pub fan_mode: Option<String>,
    /// List of supported fan modes.
    pub fan_modes: Vec<String>,
    /// Current preset mode.
    pub preset_mode: Option<String>,
    /// List of supported preset modes.
    pub preset_modes: Vec<String>,
    /// Current swing mode.
    pub swing_mode: Option<String>,
    /// List of supported swing modes.
    pub swing_modes: Vec<String>,
    /// Current horizontal swing mode.
    pub swing_horizontal_mode: Option<String>,
    /// List of supported horizontal swing modes.
    pub swing_horizontal_modes: Vec<String>,

    /// Temperature unit.
    pub temperature_unit: Option<String>,
}

impl TryFromAttributes for ClimateAttributes {
    const EXPECTED_DOMAIN: &'static str = "climate";

    type State = HvacMode;

    fn try_from_state(state: &str) -> HaStateResult<Self::State> {
        Ok(HvacMode::from(state))
    }

    fn try_from_value(attributes: &Value) -> HaStateResult<Self> {
        let friendly_name = parse_string!(attributes, friendly_name);
        let hvac_mode = parse_enum!(attributes, hvac_mode);
        let hvac_action = parse_enum!(attributes, hvac_action);
        let fan_mode = parse_string!(attributes, fan_mode);
        let preset_mode = parse_string!(attributes, preset_mode);
        let swing_mode = parse_string!(attributes, swing_mode);
        let swing_horizontal_mode = parse_string!(attributes, swing_horizontal_mode);
        let temperature_unit = parse_string!(attributes, temperature_unit);

        let supported_features = ClimateEntityFeature::from_json(attributes);

        let current_temperature = parse_f64!(attributes, current_temperature);
        let target_temperature = attributes.get("temperature").and_then(|v| v.as_f64());
        let target_temperature_high = attributes.get("target_temp_high").and_then(|v| v.as_f64());
        let target_temperature_low = attributes.get("target_temp_low").and_then(|v| v.as_f64());
        let target_temperature_step = attributes.get("target_temp_step").and_then(|v| v.as_f64());
        let min_temp = parse_f64!(attributes, min_temp);
        let max_temp = parse_f64!(attributes, max_temp);

        let current_humidity = parse_f64!(attributes, current_humidity);
        let target_humidity = attributes.get("humidity").and_then(|v| v.as_f64());
        let min_humidity = parse_f64!(attributes, min_humidity);
        let max_humidity = parse_f64!(attributes, max_humidity);
        let target_humidity_step = parse_f64!(attributes, target_humidity_step);

        let hvac_modes = parse_enum_vec!(attributes, hvac_modes);
        let fan_modes = parse_string_vec!(attributes, fan_modes);
        let preset_modes = parse_string_vec!(attributes, preset_modes);
        let swing_modes = parse_string_vec!(attributes, swing_modes);
        let swing_horizontal_modes = parse_string_vec!(attributes, swing_horizontal_modes);

        Ok(Self {
            friendly_name,
            supported_features,
            hvac_mode,
            hvac_modes,
            hvac_action,
            current_temperature,
            target_temperature,
            target_temperature_high,
            target_temperature_low,
            target_temperature_step,
            min_temp,
            max_temp,
            current_humidity,
            target_humidity,
            min_humidity,
            max_humidity,
            target_humidity_step,
            fan_mode,
            fan_modes,
            preset_mode,
            preset_modes,
            swing_mode,
            swing_modes,
            swing_horizontal_mode,
            swing_horizontal_modes,
            temperature_unit,
        })
    }
}

impl fmt::Debug for ClimateAttributes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut builder = f.debug_struct("ClimateAttributes");

        debug_option!(builder, self, friendly_name);
        builder.field("supported_features", &self.supported_features);

        debug_option!(builder, self, hvac_mode);
        debug_vec!(builder, self, hvac_modes);
        debug_option!(builder, self, hvac_action);

        debug_option!(builder, self, current_temperature);
        debug_option!(builder, self, target_temperature);
        debug_option!(builder, self, target_temperature_high);
        debug_option!(builder, self, target_temperature_low);
        debug_option!(builder, self, target_temperature_step);
        debug_option!(builder, self, min_temp);
        debug_option!(builder, self, max_temp);

        debug_option!(builder, self, current_humidity);
        debug_option!(builder, self, target_humidity);
        debug_option!(builder, self, min_humidity);
        debug_option!(builder, self, max_humidity);
        debug_option!(builder, self, target_humidity_step);

        debug_option!(builder, self, fan_mode);
        debug_vec!(builder, self, fan_modes);
        debug_option!(builder, self, preset_mode);
        debug_vec!(builder, self, preset_modes);
        debug_option!(builder, self, swing_mode);
        debug_vec!(builder, self, swing_modes);
        debug_option!(builder, self, swing_horizontal_mode);
        debug_vec!(builder, self, swing_horizontal_modes);
        debug_option!(builder, self, temperature_unit);

        builder.finish()
    }
}

/// A type alias for a climate entity.
pub type ClimateEntity = DomainEntity<ClimateAttributes>;

define_services!(
    /// Service calls for climate entities.
    ClimateServices,
    "climate"
);

impl ClimateServices {
    /// Sets the target temperature or temperature range of the climate entity target(s).
    ///
    /// This service allows setting a single target temperature or a range (high/low).
    ///
    /// # Arguments
    ///
    /// * `target` - The climate entity(s) to control.
    /// * `temperature` - The single target temperature to set.
    /// * `target_temp_high` - The upper bound of the target temperature range.
    /// * `target_temp_low` - The lower bound of the target temperature range.
    /// * `hvac_mode` - Optional HVAC mode to switch to while setting the temperature.
    ///
    /// # Errors
    ///
    /// Returns an error if the service call fails or if the provided temperatures are invalid.
    #[named]
    pub async fn set_temperature(
        &self,
        target: impl Into<HaServiceTarget>,
        temperature: Option<f64>,
        target_temp_high: Option<f64>,
        target_temp_low: Option<f64>,
        hvac_mode: Option<HvacMode>,
    ) -> HaStateResult<()> {
        let mut data = serde_json::Map::new();
        if let Some(t) = temperature {
            data.insert("temperature".to_string(), json!(t));
        }
        if let Some(t) = target_temp_high {
            data.insert("target_temp_high".to_string(), json!(t));
        }
        if let Some(t) = target_temp_low {
            data.insert("target_temp_low".to_string(), json!(t));
        }
        if let Some(m) = hvac_mode {
            data.insert("hvac_mode".to_string(), json!(m.as_str()));
        }

        self.handler
            .call_service(
                self.domain(),
                function_name!(),
                Some(Value::Object(data)),
                Some(target.into().into_json()),
            )
            .await?;
        Ok(())
    }

    /// Sets the target humidity of the climate entity target(s).
    ///
    /// # Arguments
    ///
    /// * `target` - The climate entity(s) to control.
    /// * `humidity` - The target humidity percentage (0-100).
    ///
    /// # Errors
    ///
    /// Returns an error if the service call fails or the humidity value is out of range.
    #[named]
    pub async fn set_humidity(
        &self,
        target: impl Into<HaServiceTarget>,
        humidity: u32,
    ) -> HaStateResult<()> {
        self.handler
            .call_service(
                self.domain(),
                function_name!(),
                Some(json!({ "humidity": humidity })),
                Some(target.into().into_json()),
            )
            .await?;
        Ok(())
    }

    /// Sets the fan mode of the climate entity target(s).
    ///
    /// # Arguments
    ///
    /// * `target` - The climate entity(s) to control.
    /// * `fan_mode` - The name of the fan mode to set (e.g., "low", "high", "auto").
    ///
    /// # Errors
    ///
    /// Returns an error if the service call fails or the mode is not supported by the device.
    #[named]
    pub async fn set_fan_mode(
        &self,
        target: impl Into<HaServiceTarget>,
        fan_mode: &str,
    ) -> HaStateResult<()> {
        self.handler
            .call_service(
                self.domain(),
                function_name!(),
                Some(json!({ "fan_mode": fan_mode })),
                Some(target.into().into_json()),
            )
            .await?;
        Ok(())
    }

    /// Sets the HVAC mode of the climate entity target(s).
    ///
    /// # Arguments
    ///
    /// * `target` - The climate entity(s) to control.
    /// * `hvac_mode` - The operation mode to switch to.
    ///
    /// # Errors
    ///
    /// Returns an error if the service call fails.
    #[named]
    pub async fn set_hvac_mode(
        &self,
        target: impl Into<HaServiceTarget>,
        hvac_mode: HvacMode,
    ) -> HaStateResult<()> {
        self.handler
            .call_service(
                self.domain(),
                function_name!(),
                Some(json!({ "hvac_mode": hvac_mode.as_str() })),
                Some(target.into().into_json()),
            )
            .await?;
        Ok(())
    }

    /// Sets the preset mode of the climate entity target(s).
    ///
    /// # Arguments
    ///
    /// * `target` - The climate entity(s) to control.
    /// * `preset_mode` - The name of the preset mode (e.g., "eco", "away").
    ///
    /// # Errors
    ///
    /// Returns an error if the service call fails.
    #[named]
    pub async fn set_preset_mode(
        &self,
        target: impl Into<HaServiceTarget>,
        preset_mode: &str,
    ) -> HaStateResult<()> {
        self.handler
            .call_service(
                self.domain(),
                function_name!(),
                Some(json!({ "preset_mode": preset_mode })),
                Some(target.into().into_json()),
            )
            .await?;
        Ok(())
    }

    /// Sets the swing mode of the climate entity target(s).
    ///
    /// # Arguments
    ///
    /// * `target` - The climate entity(s) to control.
    /// * `swing_mode` - The name of the swing mode (e.g., "on", "off", "vertical").
    ///
    /// # Errors
    ///
    /// Returns an error if the service call fails.
    #[named]
    pub async fn set_swing_mode(
        &self,
        target: impl Into<HaServiceTarget>,
        swing_mode: &str,
    ) -> HaStateResult<()> {
        self.handler
            .call_service(
                self.domain(),
                function_name!(),
                Some(json!({ "swing_mode": swing_mode })),
                Some(target.into().into_json()),
            )
            .await?;
        Ok(())
    }

    /// Sets the swing horizontal mode of the climate entity target(s).
    ///
    /// # Arguments
    ///
    /// * `target` - The climate entity(s) to control.
    /// * `swing_horizontal_mode` - The name of the horizontal swing mode.
    ///
    /// # Errors
    ///
    /// Returns an error if the service call fails.
    #[named]
    pub async fn set_swing_horizontal_mode(
        &self,
        target: impl Into<HaServiceTarget>,
        swing_horizontal_mode: &str,
    ) -> HaStateResult<()> {
        self.handler
            .call_service(
                self.domain(),
                function_name!(),
                Some(json!({ "swing_horizontal_mode": swing_horizontal_mode })),
                Some(target.into().into_json()),
            )
            .await?;
        Ok(())
    }

    /// Turns the climate entity target(s) on.
    ///
    /// # Arguments
    ///
    /// * `target` - The climate entity(s) to turn on.
    ///
    /// # Errors
    ///
    /// Returns an error if the service call fails.
    #[named]
    pub async fn turn_on(&self, target: impl Into<HaServiceTarget>) -> HaStateResult<()> {
        self.handler
            .call_service(
                self.domain(),
                function_name!(),
                None,
                Some(target.into().into_json()),
            )
            .await?;
        Ok(())
    }

    /// Turns the climate entity target(s) off.
    ///
    /// # Arguments
    ///
    /// * `target` - The climate entity(s) to turn off.
    ///
    /// # Errors
    ///
    /// Returns an error if the service call fails.
    #[named]
    pub async fn turn_off(&self, target: impl Into<HaServiceTarget>) -> HaStateResult<()> {
        self.handler
            .call_service(
                self.domain(),
                function_name!(),
                None,
                Some(target.into().into_json()),
            )
            .await?;
        Ok(())
    }

    /// Toggles the climate entity target(s).
    ///
    /// # Arguments
    ///
    /// * `target` - The climate entity(s) to toggle.
    ///
    /// # Errors
    ///
    /// Returns an error if the service call fails.
    #[named]
    pub async fn toggle(&self, target: impl Into<HaServiceTarget>) -> HaStateResult<()> {
        self.handler
            .call_service(
                self.domain(),
                function_name!(),
                None,
                Some(target.into().into_json()),
            )
            .await?;
        Ok(())
    }
}

impl Default for ClimateAttributes {
    fn default() -> Self {
        Self {
            friendly_name: None,
            supported_features: ClimateEntityFeature::empty(),
            hvac_mode: None,
            hvac_modes: Vec::new(),
            hvac_action: None,
            current_temperature: None,
            target_temperature: None,
            target_temperature_high: None,
            target_temperature_low: None,
            target_temperature_step: None,
            min_temp: None,
            max_temp: None,
            current_humidity: None,
            target_humidity: None,
            min_humidity: None,
            max_humidity: None,
            target_humidity_step: None,
            fan_mode: None,
            fan_modes: Vec::new(),
            preset_mode: None,
            preset_modes: Vec::new(),
            swing_mode: None,
            swing_modes: Vec::new(),
            swing_horizontal_mode: None,
            swing_horizontal_modes: Vec::new(),
            temperature_unit: None,
        }
    }
}

#[cfg(all(test, feature = "test-util"))]
mod tests {
    use super::*;
    use crate::test_utils::DomainTestHarness;
    use serde_json::json;

    #[test]
    fn test_climate_domain() {
        DomainTestHarness::<ClimateAttributes>::new()
            .test_state("heat", HvacMode::Heat)
            .test_state("off", HvacMode::Off)
            .test_attributes(
                json!({
                    "friendly_name": "Living Room Thermostat",
                    "hvac_mode": "heat",
                    "hvac_action": "heating",
                    "current_temperature": 21.5,
                    "temperature": 22.0,
                    "hvac_modes": ["off", "heat", "cool"]
                }),
                ClimateAttributes {
                    friendly_name: Some("Living Room Thermostat".to_string()),
                    hvac_mode: Some(HvacMode::Heat),
                    hvac_action: Some(HvacAction::Heating),
                    current_temperature: Some(21.5),
                    target_temperature: Some(22.0),
                    hvac_modes: vec![HvacMode::Off, HvacMode::Heat, HvacMode::Cool],
                    ..Default::default()
                },
            )
            .test_full_entity("climate.living_room", "heat", json!({}))
            .test_wrong_domain("light.kitchen");
    }
}
