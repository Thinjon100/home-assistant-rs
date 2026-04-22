use crate::state::{
    error::HaStateResult,
    service_router::{EffectStatus, ServiceCallHandler},
    target::HaServiceTarget,
};
use function_name::named;
use serde_json::{Value, json};
use std::fmt;
use std::sync::Arc;

use super::domain::{DomainEntity, TryFromAttributes};

/// The rotation direction of a fan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FanDirection {
    /// Rotating forward (standard).
    Forward,
    /// Rotating in reverse (counter-clockwise).
    Reverse,
    /// An unknown or custom direction.
    Unknown(String),
}

impl FanDirection {
    /// Converts the fan direction to a string slice.
    ///
    /// # Returns
    ///
    /// A string slice representing the fan direction.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Forward => "forward",
            Self::Reverse => "reverse",
            Self::Unknown(_s) => "unknown", // Should probably be original string but internal match uses &str
        }
    }
}

impl From<&str> for FanDirection {
    fn from(s: &str) -> Self {
        match s {
            "forward" => Self::Forward,
            "reverse" => Self::Reverse,
            _ => Self::Unknown(s.to_string()),
        }
    }
}

/// Bit flags representing the supported features of a fan entity.
pub struct FanEntityFeature;
impl FanEntityFeature {
    /// Fan speed can be set via percentage.
    pub const SET_SPEED: u32 = 1;
    /// Fan can oscillate (move side to side).
    pub const OSCILLATE: u32 = 2;
    /// Fan rotation direction can be changed.
    pub const DIRECTION: u32 = 4;
    /// Fan supports preset modes (e.g., "breeze").
    pub const PRESET_MODE: u32 = 8;
    /// Fan can be turned off via service call.
    pub const TURN_OFF: u32 = 16;
    /// Fan can be turned on via service call.
    pub const TURN_ON: u32 = 32;
}

/// Attributes of a fan entity.
#[derive(Clone)]
pub struct FanAttributes {
    /// Human-readable name.
    pub friendly_name: Option<String>,
    /// Bit flags representing supported features.
    pub supported_features: u32,

    /// Current fan speed as a percentage (0-100).
    pub percentage: Option<u8>,
    /// Whether the fan is currently oscillating.
    pub oscillating: Option<bool>,
    /// The current rotation direction.
    pub direction: Option<FanDirection>,
    /// The currently active preset mode.
    pub preset_mode: Option<String>,
    /// List of available preset modes.
    pub preset_modes: Vec<String>,
    /// The number of discrete speeds supported by the fan.
    pub speed_count: u32,
}

impl TryFromAttributes for FanAttributes {
    const EXPECTED_DOMAIN: &'static str = "fan";

    type State = String;

    fn try_from_state(state: &str) -> HaStateResult<Self::State> {
        Ok(state.to_string())
    }

    fn try_from_value(attributes: &Value) -> HaStateResult<Self> {
        let friendly_name = parse_string!(attributes, friendly_name);
        let direction = parse_enum!(attributes, direction);
        let preset_mode = parse_string!(attributes, preset_mode);

        let supported_features = attributes
            .get("supported_features")
            .and_then(|v| v.as_u64())
            .unwrap_or(0) as u32;

        let percentage = parse_u64_as!(attributes, percentage, u8);

        let speed_count = attributes
            .get("speed_count")
            .and_then(|v| v.as_u64())
            .unwrap_or(100) as u32;

        let oscillating = attributes.get("oscillating").and_then(|v| v.as_bool());

        let preset_modes = parse_string_vec!(attributes, preset_modes);

        Ok(Self {
            friendly_name,
            supported_features,
            percentage,
            oscillating,
            direction,
            preset_mode,
            preset_modes,
            speed_count,
        })
    }
}

impl fmt::Debug for FanAttributes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut builder = f.debug_struct("FanAttributes");

        debug_option!(builder, self, friendly_name);
        builder.field("supported_features", &self.supported_features);

        debug_option!(builder, self, percentage);
        debug_option!(builder, self, oscillating);
        debug_option!(builder, self, direction);
        debug_option!(builder, self, preset_mode);
        debug_vec!(builder, self, preset_modes);

        builder.field("speed_count", &self.speed_count);

        builder.finish()
    }
}

/// A type alias for a fan entity.
pub type FanEntity = DomainEntity<FanAttributes>;

/// Service calls for fan entities.
pub struct FanServices {
    handler: Arc<dyn ServiceCallHandler>,
}

impl FanServices {
    /// Creates a new instance of `FanServices`.
    ///
    /// # Arguments
    ///
    /// * `handler` - The service call handler to use.
    pub fn new(handler: Arc<dyn ServiceCallHandler>) -> Self {
        Self { handler }
    }

    fn domain(&self) -> &'static str {
        "fan"
    }

    /// Sets the rotation direction of the fan.
    ///
    /// # Arguments
    ///
    /// * `target` - The fan entity(s) to control.
    /// * `direction` - The direction to set.
    ///
    /// # Errors
    ///
    /// Returns an error if the service call fails.
    #[named]
    pub async fn set_direction(
        &self,
        target: impl Into<HaServiceTarget>,
        direction: FanDirection,
    ) -> HaStateResult<()> {
        self.handler
            .call_service(
                self.domain(),
                function_name!(),
                EffectStatus::Stable,
                Some(json!({ "direction": direction.as_str() })),
                Some(target.into().into_json()),
            )
            .await?;
        Ok(())
    }

    /// Sets the oscillation state of the fan.
    ///
    /// # Arguments
    ///
    /// * `target` - The fan entity(s) to control.
    /// * `oscillating` - `true` to start oscillating, `false` to stop.
    ///
    /// # Errors
    ///
    /// Returns an error if the service call fails.
    #[named]
    pub async fn set_oscillate(
        &self,
        target: impl Into<HaServiceTarget>,
        oscillating: bool,
    ) -> HaStateResult<()> {
        self.handler
            .call_service(
                self.domain(),
                function_name!(),
                EffectStatus::Stable,
                Some(json!({ "oscillating": oscillating })),
                Some(target.into().into_json()),
            )
            .await?;
        Ok(())
    }

    /// Sets the fan speed as a percentage.
    ///
    /// # Arguments
    ///
    /// * `target` - The fan entity(s) to control.
    /// * `percentage` - The speed percentage (0-100).
    ///
    /// # Errors
    ///
    /// Returns an error if the service call fails or if the percentage is invalid.
    #[named]
    pub async fn set_percentage(
        &self,
        target: impl Into<HaServiceTarget>,
        percentage: u32,
    ) -> HaStateResult<()> {
        self.handler
            .call_service(
                self.domain(),
                function_name!(),
                EffectStatus::Stable,
                Some(json!({ "percentage": percentage })),
                Some(target.into().into_json()),
            )
            .await?;
        Ok(())
    }

    /// Sets the preset mode of the fan.
    ///
    /// # Arguments
    ///
    /// * `target` - The fan entity(s) to control.
    /// * `preset_mode` - The name of the preset mode to set.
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
                EffectStatus::Stable,
                Some(json!({ "preset_mode": preset_mode })),
                Some(target.into().into_json()),
            )
            .await?;
        Ok(())
    }

    /// Turns the fan on, optionally setting a speed or preset mode.
    ///
    /// # Arguments
    ///
    /// * `target` - The fan entity(s) to turn on.
    /// * `percentage` - Optional speed percentage.
    /// * `preset_mode` - Optional preset mode.
    ///
    /// # Errors
    ///
    /// Returns an error if the service call fails.
    #[named]
    pub async fn turn_on(
        &self,
        target: impl Into<HaServiceTarget>,
        percentage: Option<u32>,
        preset_mode: Option<&str>,
    ) -> HaStateResult<()> {
        let mut data = serde_json::Map::new();
        if let Some(p) = percentage {
            data.insert("percentage".to_string(), json!(p));
        }
        if let Some(m) = preset_mode {
            data.insert("preset_mode".to_string(), json!(m));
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

    /// Turns the fan off.
    ///
    /// # Arguments
    ///
    /// * `target` - The fan entity(s) to turn off.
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
                EffectStatus::Stable,
                None,
                Some(target.into().into_json()),
            )
            .await?;
        Ok(())
    }

    /// Toggles the fan's power state.
    ///
    /// # Arguments
    ///
    /// * `target` - The fan entity(s) to toggle.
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
                EffectStatus::Stable,
                None,
                Some(target.into().into_json()),
            )
            .await?;
        Ok(())
    }

    /// Increases the fan speed by a percentage step.
    ///
    /// # Arguments
    ///
    /// * `target` - The fan entity(s) to control.
    /// * `percentage_step` - Optional percentage step to increase by.
    ///
    /// # Errors
    ///
    /// Returns an error if the service call fails.
    #[named]
    pub async fn increase_speed(
        &self,
        target: impl Into<HaServiceTarget>,
        percentage_step: Option<u32>,
    ) -> HaStateResult<()> {
        let mut data = serde_json::Map::new();
        if let Some(step) = percentage_step {
            data.insert("percentage_step".to_string(), json!(step));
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

    /// Decreases the fan speed by a percentage step.
    ///
    /// # Arguments
    ///
    /// * `target` - The fan entity(s) to control.
    /// * `percentage_step` - Optional percentage step to decrease by.
    ///
    /// # Errors
    ///
    /// Returns an error if the service call fails.
    #[named]
    pub async fn decrease_speed(
        &self,
        target: impl Into<HaServiceTarget>,
        percentage_step: Option<u32>,
    ) -> HaStateResult<()> {
        let mut data = serde_json::Map::new();
        if let Some(step) = percentage_step {
            data.insert("percentage_step".to_string(), json!(step));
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
}
