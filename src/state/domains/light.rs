use serde_json::Value;
use std::fmt;
use std::sync::Arc;

use crate::state::error::HaStateResult;
use crate::state::service_router::{EffectStatus, ServiceCallHandler};
use crate::state::target::HaServiceTarget;
use function_name::named;

use super::domain::{DomainEntity, TryFromAttributes};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ColorMode {
    OnOff,
    Brightness,
    ColorTemp,
    Hs,
    Rgb,
    Rgbw,
    Rgbww,
    Xy,
    White,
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

pub struct LightEntityFeature;
impl LightEntityFeature {
    pub const EFFECT: u32 = 4;
    pub const FLASH: u32 = 8;
    pub const TRANSITION: u32 = 16;
}

#[derive(Clone)]
pub struct LightAttributes {
    pub friendly_name: Option<String>,
    pub supported_features: u32,
    pub supported_color_modes: Vec<ColorMode>,
    pub color_mode: Option<ColorMode>,
    pub brightness: Option<u8>,

    // Temperature (Modern Home Assistant uses Kelvin)
    pub color_temp_kelvin: Option<u16>,
    pub min_color_temp_kelvin: Option<u16>,
    pub max_color_temp_kelvin: Option<u16>,

    // Color Arrays
    pub rgb_color: Option<(u8, u8, u8)>,
    pub hs_color: Option<(f64, f64)>, // Hue (0-360) and Saturation (0-100)
    pub xy_color: Option<(f64, f64)>, // X and Y coordinates (0.0 - 1.0)
    pub rgbw_color: Option<(u8, u8, u8, u8)>,
    pub rgbww_color: Option<(u8, u8, u8, u8, u8)>,
    pub white: Option<u8>,

    // Effects
    pub effect: Option<String>,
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

        let supported_features = attributes
            .get("supported_features")
            .and_then(|v| v.as_u64())
            .unwrap_or(0) as u32;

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

pub type LightEntity = DomainEntity<LightAttributes>;

#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct LightTurnOnParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transition: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rgb_color: Option<(u8, u8, u8)>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color_temp_kelvin: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub brightness_pct: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub brightness_step_pct: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub effect: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rgbw_color: Option<(u8, u8, u8, u8)>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rgbww_color: Option<(u8, u8, u8, u8, u8)>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hs_color: Option<(f64, f64)>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub xy_color: Option<(f64, f64)>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub brightness: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub brightness_step: Option<i16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub white: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub profile: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flash: Option<String>,
}

#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct LightTurnOffParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transition: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flash: Option<String>,
}

pub struct LightServices {
    handler: Arc<dyn ServiceCallHandler>,
}

impl LightServices {
    pub fn new(handler: Arc<dyn ServiceCallHandler>) -> Self {
        Self { handler }
    }

    fn domain(&self) -> &'static str {
        "light"
    }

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
                EffectStatus::Stable,
                service_data,
                Some(target.into().into_json()),
            )
            .await?;
        Ok(())
    }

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
                EffectStatus::Stable,
                service_data,
                Some(target.into().into_json()),
            )
            .await?;
        Ok(())
    }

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
                EffectStatus::Stable,
                service_data,
                Some(target.into().into_json()),
            )
            .await?;
        Ok(())
    }
}
