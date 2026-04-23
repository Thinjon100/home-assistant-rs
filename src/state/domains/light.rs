use serde_json::Value;
use std::fmt;

use crate::state::{error::HaStateResult, target::HaServiceTarget};
use function_name::named;

use super::domain::{DomainEntity, TryFromAttributes};

/// Represents the color mode of a light.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum ColorMode {
    /// Light only supports turning on or off.
    OnOff,
    /// Light supports brightness control.
    Brightness,
    /// Light supports color temperature (Kelvin).
    ColorTemp,
    /// Light supports Hue and Saturation color.
    Hs,
    /// Light supports RGB color.
    Rgb,
    /// Light supports RGBW color.
    Rgbw,
    /// Light supports RGBWW color.
    Rgbww,
    /// Light supports XY color coordinates.
    Xy,
    /// Light supports white channel control.
    White,
    /// Unknown or unsupported color mode.
    Unknown(String),
}

impl From<&str> for ColorMode {
    fn from(s: &str) -> Self {
        match s {
            "onoff" => Self::OnOff,
            "brightness" => Self::Brightness,
            "color_temp" => Self::ColorTemp,
            "hs" => Self::Hs,
            "rgb" => Self::Rgb,
            "rgbw" => Self::Rgbw,
            "rgbww" => Self::Rgbww,
            "xy" => Self::Xy,
            "white" => Self::White,
            _ => Self::Unknown(s.to_string()),
        }
    }
}

define_features!(LightEntityFeature, LightAttributes, {
    /// Light supports effects (e.g., rainbow, strobe).
    EFFECT = 4 => supports_effect,
    /// Light supports flashing.
    FLASH = 8 => supports_flash,
    /// Light supports transitions between states.
    TRANSITION = 16 => supports_transition,
});

/// Attributes of a light entity.
#[derive(Clone, PartialEq)]
pub struct LightAttributes {
    /// Human-readable name.
    pub friendly_name: Option<String>,
    /// Bitmask of supported features.
    pub supported_features: LightEntityFeature,
    /// List of color modes supported by this light.
    pub supported_color_modes: Vec<ColorMode>,
    /// Current color mode of the light.
    pub color_mode: Option<ColorMode>,
    /// Brightness of the light (0-255).
    pub brightness: Option<u8>,

    /// Current color temperature in Kelvin.
    pub color_temp_kelvin: Option<u16>,
    /// Minimum supported color temperature in Kelvin.
    pub min_color_temp_kelvin: Option<u16>,
    /// Maximum supported color temperature in Kelvin.
    pub max_color_temp_kelvin: Option<u16>,

    /// RGB color (Red, Green, Blue).
    pub rgb_color: Option<(u8, u8, u8)>,
    /// HS color (Hue 0-360, Saturation 0-100).
    pub hs_color: Option<(f64, f64)>,
    /// XY color (X and Y coordinates 0.0-1.0).
    pub xy_color: Option<(f64, f64)>,
    /// RGBW color (Red, Green, Blue, White).
    pub rgbw_color: Option<(u8, u8, u8, u8)>,
    /// RGBWW color (Red, Green, Blue, Cold White, Warm White).
    pub rgbww_color: Option<(u8, u8, u8, u8, u8)>,
    /// White channel brightness (0-255).
    pub white: Option<u8>,

    /// Current effect name.
    pub effect: Option<String>,
    /// List of available effects.
    pub effect_list: Vec<String>,
}

impl TryFromAttributes for LightAttributes {
    const EXPECTED_DOMAIN: &'static str = "light";

    type State = String;

    fn try_from_state(state: &str) -> HaStateResult<Self::State> {
        Ok(state.to_string())
    }

    fn try_from_value(attributes: &Value) -> HaStateResult<Self> {
        let friendly_name = parse_string!(attributes, friendly_name);
        let color_mode = parse_enum!(attributes, color_mode);
        let supported_features = LightEntityFeature::from_json(attributes);

        let brightness = parse_u64_as!(attributes, brightness, u8);
        let color_temp_kelvin = parse_u64_as!(attributes, color_temp_kelvin, u16);
        let min_color_temp_kelvin = parse_u64_as!(attributes, min_color_temp_kelvin, u16);
        let max_color_temp_kelvin = parse_u64_as!(attributes, max_color_temp_kelvin, u16);

        // --- Color Mode Arrays ---
        let supported_color_modes = attributes
            .get("supported_color_modes")
            .and_then(|v| v.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|v| v.as_str().map(ColorMode::from))
                    .collect::<Vec<ColorMode>>()
            })
            .unwrap_or_default();

        // --- Numeric Tuple Arrays ---

        // RGB: Expects exactly 3 integers
        let rgb_color = attributes
            .get("rgb_color")
            .and_then(|v| v.as_array())
            .and_then(|arr| {
                if arr.len() == 3 {
                    Some((
                        arr[0].as_u64()? as u8,
                        arr[1].as_u64()? as u8,
                        arr[2].as_u64()? as u8,
                    ))
                } else {
                    None
                }
            });

        // HS: Expects exactly 2 floats/numbers
        let hs_color = attributes
            .get("hs_color")
            .and_then(|v| v.as_array())
            .and_then(|arr| {
                if arr.len() == 2 {
                    Some((arr[0].as_f64()?, arr[1].as_f64()?))
                } else {
                    None
                }
            });

        // XY: Expects exactly 2 floats
        let xy_color = attributes
            .get("xy_color")
            .and_then(|v| v.as_array())
            .and_then(|arr| {
                if arr.len() == 2 {
                    Some((arr[0].as_f64()?, arr[1].as_f64()?))
                } else {
                    None
                }
            });

        // RGBW: Expects exactly 4 integers
        let rgbw_color = attributes
            .get("rgbw_color")
            .and_then(|v| v.as_array())
            .and_then(|arr| {
                if arr.len() == 4 {
                    Some((
                        arr[0].as_u64()? as u8,
                        arr[1].as_u64()? as u8,
                        arr[2].as_u64()? as u8,
                        arr[3].as_u64()? as u8,
                    ))
                } else {
                    None
                }
            });

        // RGBWW: Expects exactly 5 integers
        let rgbww_color = attributes
            .get("rgbww_color")
            .and_then(|v| v.as_array())
            .and_then(|arr| {
                if arr.len() == 5 {
                    Some((
                        arr[0].as_u64()? as u8,
                        arr[1].as_u64()? as u8,
                        arr[2].as_u64()? as u8,
                        arr[3].as_u64()? as u8,
                        arr[4].as_u64()? as u8,
                    ))
                } else {
                    None
                }
            });

        let white = attributes
            .get("white")
            .and_then(|v| v.as_u64())
            .map(|v| v as u8);

        let effect = attributes
            .get("effect")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());

        let effect_list = attributes
            .get("effect_list")
            .and_then(|v| v.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|v| v.as_str().map(|s| s.to_string()))
                    .collect::<Vec<String>>()
            })
            .unwrap_or_default();

        Ok(Self {
            friendly_name,
            supported_features,
            supported_color_modes,
            color_mode,
            brightness,
            color_temp_kelvin,
            min_color_temp_kelvin,
            max_color_temp_kelvin,
            rgb_color,
            hs_color,
            xy_color,
            rgbw_color,
            rgbww_color,
            white,
            effect,
            effect_list,
        })
    }
}

impl fmt::Debug for LightAttributes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut builder = f.debug_struct("LightAttributes");

        debug_option!(builder, self, friendly_name);
        builder.field("supported_features", &self.supported_features);

        debug_vec!(builder, self, supported_color_modes);
        debug_option!(builder, self, color_mode);
        debug_option!(builder, self, brightness);
        debug_option!(builder, self, color_temp_kelvin);
        debug_option!(builder, self, min_color_temp_kelvin);
        debug_option!(builder, self, max_color_temp_kelvin);
        debug_option!(builder, self, rgb_color);
        debug_option!(builder, self, hs_color);
        debug_option!(builder, self, xy_color);
        debug_option!(builder, self, rgbw_color);
        debug_option!(builder, self, rgbww_color);
        debug_option!(builder, self, white);
        debug_option!(builder, self, effect);
        debug_vec!(builder, self, effect_list);

        builder.finish()
    }
}

/// A type alias for a light entity.
pub type LightEntity = DomainEntity<LightAttributes>;

/// Parameters for the `turn_on` service call for lights.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct LightTurnOnParams {
    /// Transition duration in seconds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transition: Option<f64>,
    /// Set the RGB color (Red, Green, Blue).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rgb_color: Option<(u8, u8, u8)>,
    /// Set the color temperature in Kelvin.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color_temp_kelvin: Option<u16>,
    /// Set brightness by percentage (0-100).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub brightness_pct: Option<f64>,
    /// Increment/decrement brightness by percentage.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub brightness_step_pct: Option<f64>,
    /// Set a light effect.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub effect: Option<String>,
    /// Set the RGBW color (Red, Green, Blue, White).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rgbw_color: Option<(u8, u8, u8, u8)>,
    /// Set the RGBWW color (Red, Green, Blue, Cold White, Warm White).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rgbww_color: Option<(u8, u8, u8, u8, u8)>,
    /// Set color by common name (e.g., "red", "blue").
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color_name: Option<String>,
    /// Set color by Hue and Saturation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hs_color: Option<(f64, f64)>,
    /// Set color by XY coordinates.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub xy_color: Option<(f64, f64)>,
    /// Set absolute brightness (0-255).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub brightness: Option<u8>,
    /// Increment/decrement absolute brightness.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub brightness_step: Option<i16>,
    /// Enable white mode.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub white: Option<bool>,
    /// Set a light profile.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub profile: Option<String>,
    /// Set a flash effect ("short" or "long").
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flash: Option<String>,
}

/// Parameters for the `turn_off` service call for lights.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct LightTurnOffParams {
    /// Transition duration in seconds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transition: Option<f64>,
    /// Set a flash effect ("short" or "long").
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flash: Option<String>,
}

define_services!(
    /// Service calls for light entities.
    LightServices,
    "light"
);

impl LightServices {
    /// Turns the light on.
    ///
    /// # Arguments
    ///
    /// * `target` - The light entity(s) to turn on.
    /// * `params` - Optional parameters like brightness, color, and transition.
    ///
    /// # Errors
    ///
    /// Returns an error if the service call fails.
    #[named]
    pub async fn turn_on(
        &self,
        target: impl Into<HaServiceTarget>,
        params: Option<LightTurnOnParams>,
    ) -> HaStateResult<()> {
        let service_data = params.map(|p| serde_json::to_value(p).unwrap());
        self.handler
            .call_service(
                self.domain(),
                function_name!(),
                service_data,
                Some(target.into().into_json()),
            )
            .await?;
        Ok(())
    }

    /// Turns the light off.
    ///
    /// # Arguments
    ///
    /// * `target` - The light entity(s) to turn off.
    /// * `params` - Optional parameters like transition and flash.
    ///
    /// # Errors
    ///
    /// Returns an error if the service call fails.
    #[named]
    pub async fn turn_off(
        &self,
        target: impl Into<HaServiceTarget>,
        params: Option<LightTurnOffParams>,
    ) -> HaStateResult<()> {
        let service_data = params.map(|p| serde_json::to_value(p).unwrap());
        self.handler
            .call_service(
                self.domain(),
                function_name!(),
                service_data,
                Some(target.into().into_json()),
            )
            .await?;
        Ok(())
    }

    /// Toggles the light's state.
    ///
    /// # Arguments
    ///
    /// * `target` - The light entity(s) to toggle.
    /// * `params` - Optional parameters to apply if the light turns on.
    ///
    /// # Errors
    ///
    /// Returns an error if the service call fails.
    #[named]
    pub async fn toggle(
        &self,
        target: impl Into<HaServiceTarget>,
        params: Option<LightTurnOnParams>,
    ) -> HaStateResult<()> {
        let service_data = params.map(|p| serde_json::to_value(p).unwrap());
        self.handler
            .call_service(
                self.domain(),
                function_name!(),
                service_data,
                Some(target.into().into_json()),
            )
            .await?;
        Ok(())
    }
}

#[cfg(all(test, feature = "test-util"))]
mod tests {
    use super::*;
    use crate::test_utils::DomainTestHarness;
    use serde_json::json;

    #[test]
    fn test_light_domain() {
        DomainTestHarness::<LightAttributes>::new()
            .test_state("on", "on".to_string())
            .test_state("off", "off".to_string())
            .test_attributes(
                json!({
                    "friendly_name": "Kitchen Light",
                    "supported_features": 4, // EFFECT
                    "brightness": 128,
                    "color_mode": "brightness",
                    "supported_color_modes": ["onoff", "brightness"]
                }),
                LightAttributes {
                    friendly_name: Some("Kitchen Light".to_string()),
                    supported_features: LightEntityFeature::EFFECT,
                    supported_color_modes: vec![ColorMode::OnOff, ColorMode::Brightness],
                    color_mode: Some(ColorMode::Brightness),
                    brightness: Some(128),
                    ..Default::default()
                },
            )
            .test_full_entity("light.kitchen", "on", json!({}))
            .test_wrong_domain("switch.kitchen");
    }
}

impl Default for LightAttributes {
    fn default() -> Self {
        Self {
            friendly_name: None,
            supported_features: LightEntityFeature::empty(),
            supported_color_modes: Vec::new(),
            color_mode: None,
            brightness: None,
            color_temp_kelvin: None,
            min_color_temp_kelvin: None,
            max_color_temp_kelvin: None,
            rgb_color: None,
            hs_color: None,
            xy_color: None,
            rgbw_color: None,
            rgbww_color: None,
            white: None,
            effect: None,
            effect_list: Vec::new(),
        }
    }
}
