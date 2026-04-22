use serde_json::{Value, json};
use std::{fmt, sync::Arc};

use crate::state::{
    error::HaStateResult,
    service_router::{EffectStatus, ServiceCallHandler},
    target::HaServiceTarget,
};
use function_name::named;

use super::domain::{DomainEntity, TryFromAttributes};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HvacMode {
    Off,
    Heat,
    Cool,
    HeatCool,
    Auto,
    Dry,
    FanOnly,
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HvacAction {
    Off,
    Heating,
    Cooling,
    Drying,
    Idle,
    Fan,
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

pub struct ClimateEntityFeature;
impl ClimateEntityFeature {
    pub const TARGET_TEMPERATURE: u32 = 1;
    pub const TARGET_TEMPERATURE_RANGE: u32 = 2;
    pub const TARGET_HUMIDITY: u32 = 4;
    pub const FAN_MODE: u32 = 8;
    pub const PRESET_MODE: u32 = 16;
    pub const SWING_MODE: u32 = 32;
    pub const SWING_HORIZONTAL_MODE: u32 = 64;
    pub const TURN_OFF: u32 = 128;
    pub const TURN_ON: u32 = 256;
}

#[derive(Clone)]
pub struct ClimateAttributes {
    pub friendly_name: Option<String>,
    pub supported_features: u32,

    pub hvac_mode: Option<HvacMode>,
    pub hvac_modes: Vec<HvacMode>,
    pub hvac_action: Option<HvacAction>,

    // Temperature Settings
    pub current_temperature: Option<f64>,
    pub target_temperature: Option<f64>,
    pub target_temperature_high: Option<f64>,
    pub target_temperature_low: Option<f64>,
    pub target_temperature_step: Option<f64>,
    pub min_temp: Option<f64>,
    pub max_temp: Option<f64>,

    // Humidity Settings
    pub current_humidity: Option<f64>,
    pub target_humidity: Option<f64>,
    pub min_humidity: Option<f64>,
    pub max_humidity: Option<f64>,
    pub target_humidity_step: Option<f64>,

    // Operation Modes
    pub fan_mode: Option<String>,
    pub fan_modes: Vec<String>,
    pub preset_mode: Option<String>,
    pub preset_modes: Vec<String>,
    pub swing_mode: Option<String>,
    pub swing_modes: Vec<String>,
    pub swing_horizontal_mode: Option<String>,
    pub swing_horizontal_modes: Vec<String>,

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

        let supported_features = attributes
            .get("supported_features")
            .and_then(|v| v.as_u64())
            .unwrap_or(0) as u32;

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

pub type ClimateEntity = DomainEntity<ClimateAttributes>;

pub struct ClimateServices {
    handler: Arc<dyn ServiceCallHandler>,
}

impl ClimateServices {
    pub fn new(handler: Arc<dyn ServiceCallHandler>) -> Self {
        Self { handler }
    }

    fn domain(&self) -> &'static str {
        "climate"
    }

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
                EffectStatus::Stable,
                Some(Value::Object(data)),
                Some(target.into().into_json()),
            )
            .await?;
        Ok(())
    }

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
                EffectStatus::Stable,
                Some(json!({ "humidity": humidity })),
                Some(target.into().into_json()),
            )
            .await?;
        Ok(())
    }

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
                EffectStatus::Stable,
                Some(json!({ "fan_mode": fan_mode })),
                Some(target.into().into_json()),
            )
            .await?;
        Ok(())
    }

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
                EffectStatus::Stable,
                Some(json!({ "hvac_mode": hvac_mode.as_str() })),
                Some(target.into().into_json()),
            )
            .await?;
        Ok(())
    }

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
                EffectStatus::Stable,
                Some(json!({ "preset_mode": preset_mode })),
                Some(target.into().into_json()),
            )
            .await?;
        Ok(())
    }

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
                EffectStatus::Stable,
                Some(json!({ "swing_mode": swing_mode })),
                Some(target.into().into_json()),
            )
            .await?;
        Ok(())
    }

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
                EffectStatus::Stable,
                Some(json!({ "swing_horizontal_mode": swing_horizontal_mode })),
                Some(target.into().into_json()),
            )
            .await?;
        Ok(())
    }

    #[named]
    pub async fn turn_on(&self, target: impl Into<HaServiceTarget>) -> HaStateResult<()> {
        self.handler
            .call_service(
                self.domain(),
                function_name!(),
                EffectStatus::Stable,
                None,
                Some(target.into().into_json()),
            )
            .await?;
        Ok(())
    }

    #[named]
    pub async fn turn_off(&self, target: impl Into<HaServiceTarget>) -> HaStateResult<()> {
        self.handler
            .call_service(
                self.domain(),
                function_name!(),
                EffectStatus::Stable,
                None,
                Some(target.into().into_json()),
            )
            .await?;
        Ok(())
    }

    #[named]
    pub async fn toggle(&self, target: impl Into<HaServiceTarget>) -> HaStateResult<()> {
        self.handler
            .call_service(
                self.domain(),
                function_name!(),
                EffectStatus::Stable,
                None,
                Some(target.into().into_json()),
            )
            .await?;
        Ok(())
    }
}
