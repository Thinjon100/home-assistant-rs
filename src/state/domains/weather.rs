use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{collections::HashMap, fmt, sync::Arc};

use super::domain::{DomainEntity, TryFromAttributes};
use crate::state::error::HaStateResult;
use crate::state::service_router::{EffectStatus, ServiceCallHandler};
use crate::state::target::HaServiceTarget;
use function_name::named;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(from = "String")]
pub enum WeatherCondition {
    ClearNight,
    Cloudy,
    Exceptional,
    Fog,
    Hail,
    Lightning,
    LightningRainy,
    PartlyCloudy,
    Pouring,
    Rainy,
    Snowy,
    SnowyRainy,
    Sunny,
    Windy,
    WindyVariant,
    Unknown(String),
}

impl From<String> for WeatherCondition {
    fn from(s: String) -> Self {
        Self::from(s.as_str())
    }
}

impl From<&str> for WeatherCondition {
    fn from(s: &str) -> Self {
        match s {
            "clear-night" => Self::ClearNight,
            "cloudy" => Self::Cloudy,
            "exceptional" => Self::Exceptional,
            "fog" => Self::Fog,
            "hail" => Self::Hail,
            "lightning" => Self::Lightning,
            "lightning-rainy" => Self::LightningRainy,
            "partlycloudy" => Self::PartlyCloudy,
            "pouring" => Self::Pouring,
            "rainy" => Self::Rainy,
            "snowy" => Self::Snowy,
            "snowy-rainy" => Self::SnowyRainy,
            "sunny" => Self::Sunny,
            "windy" => Self::Windy,
            "windy-variant" => Self::WindyVariant,
            _ => Self::Unknown(s.to_string()),
        }
    }
}

pub struct WeatherEntityFeature;
impl WeatherEntityFeature {
    pub const FORECAST_DAILY: u32 = 1;
    pub const FORECAST_HOURLY: u32 = 2;
    pub const FORECAST_TWICE_DAILY: u32 = 4;
}

#[derive(Clone, Serialize, Deserialize, PartialEq)]
pub struct WeatherAttributes {
    pub friendly_name: Option<String>,
    pub supported_features: u32,
    pub temperature: Option<f64>,
    pub temperature_unit: Option<String>,
    pub humidity: Option<f64>,
    pub pressure: Option<f64>,
    pub pressure_unit: Option<String>,
    pub wind_speed: Option<f64>,
    pub wind_speed_unit: Option<String>,
    pub wind_bearing: Option<f64>,
    pub wind_gust_speed: Option<f64>,
    pub visibility: Option<f64>,
    pub visibility_unit: Option<String>,
    pub precipitation_unit: Option<String>,
    pub ozone: Option<f64>,
    pub cloud_coverage: Option<f64>,
    pub uv_index: Option<f64>,
    pub apparent_temperature: Option<f64>,
    pub dew_point: Option<f64>,
    pub attribution: Option<String>,
}

impl TryFromAttributes for WeatherAttributes {
    const EXPECTED_DOMAIN: &'static str = "weather";
    type State = WeatherCondition;

    fn try_from_state(state: &str) -> HaStateResult<Self::State> {
        Ok(WeatherCondition::from(state))
    }

    fn try_from_value(attributes: &Value) -> HaStateResult<Self> {
        let friendly_name = parse_string!(attributes, friendly_name);
        let supported_features = attributes
            .get("supported_features")
            .and_then(|v| v.as_u64())
            .unwrap_or(0) as u32;

        let temperature = parse_f64!(attributes, temperature);
        let temperature_unit = parse_string!(attributes, temperature_unit);
        let humidity = parse_f64!(attributes, humidity);
        let pressure = parse_f64!(attributes, pressure);
        let pressure_unit = parse_string!(attributes, pressure_unit);
        let wind_speed = parse_f64!(attributes, wind_speed);
        let wind_speed_unit = parse_string!(attributes, wind_speed_unit);
        let wind_bearing = parse_f64!(attributes, wind_bearing);
        let wind_gust_speed = parse_f64!(attributes, wind_gust_speed);
        let visibility = parse_f64!(attributes, visibility);
        let visibility_unit = parse_string!(attributes, visibility_unit);
        let precipitation_unit = parse_string!(attributes, precipitation_unit);
        let ozone = parse_f64!(attributes, ozone);
        let cloud_coverage = parse_f64!(attributes, cloud_coverage);
        let uv_index = parse_f64!(attributes, uv_index);
        let apparent_temperature = parse_f64!(attributes, apparent_temperature);
        let dew_point = parse_f64!(attributes, dew_point);
        let attribution = parse_string!(attributes, attribution);

        Ok(Self {
            friendly_name,
            supported_features,
            temperature,
            temperature_unit,
            humidity,
            pressure,
            pressure_unit,
            wind_speed,
            wind_speed_unit,
            wind_bearing,
            wind_gust_speed,
            visibility,
            visibility_unit,
            precipitation_unit,
            ozone,
            cloud_coverage,
            uv_index,
            apparent_temperature,
            dew_point,
            attribution,
        })
    }
}

impl fmt::Debug for WeatherAttributes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut builder = f.debug_struct("WeatherAttributes");
        debug_option!(builder, self, friendly_name);
        builder.field("supported_features", &self.supported_features);
        debug_option!(builder, self, temperature);
        debug_option!(builder, self, temperature_unit);
        debug_option!(builder, self, humidity);
        debug_option!(builder, self, pressure);
        debug_option!(builder, self, pressure_unit);
        debug_option!(builder, self, wind_speed);
        debug_option!(builder, self, wind_speed_unit);
        debug_option!(builder, self, wind_bearing);
        debug_option!(builder, self, wind_gust_speed);
        debug_option!(builder, self, visibility);
        debug_option!(builder, self, visibility_unit);
        debug_option!(builder, self, precipitation_unit);
        debug_option!(builder, self, ozone);
        debug_option!(builder, self, cloud_coverage);
        debug_option!(builder, self, uv_index);
        debug_option!(builder, self, apparent_temperature);
        debug_option!(builder, self, dew_point);
        debug_option!(builder, self, attribution);
        builder.finish()
    }
}

pub type WeatherEntity = DomainEntity<WeatherAttributes>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ForecastType {
    Daily,
    Hourly,
    TwiceDaily,
}

impl ForecastType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Daily => "daily",
            Self::Hourly => "hourly",
            Self::TwiceDaily => "twice_daily",
        }
    }
}

impl fmt::Display for ForecastType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ForecastItem {
    pub datetime: String,
    pub condition: WeatherCondition,
    pub temperature: f64,
    pub templow: Option<f64>,
    pub pressure: Option<f64>,
    pub cloud_coverage: Option<f64>,
    pub wind_speed: Option<f64>,
    pub wind_bearing: Option<f64>,
    pub uv_index: Option<f64>,
    pub precipitation_probability: Option<f64>,
    pub precipitation: Option<f64>,
    pub dew_point: Option<f64>,
    pub wind_gust_speed: Option<f64>,
    pub humidity: Option<f64>,
    pub apparent_temperature: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ForecastResponse {
    pub forecast: Vec<ForecastItem>,
}

pub struct WeatherServices {
    handler: Arc<dyn ServiceCallHandler>,
}

pub type WeatherGetForecastsResponse = HashMap<String, ForecastResponse>;

impl WeatherServices {
    pub fn new(handler: Arc<dyn ServiceCallHandler>) -> Self {
        Self { handler }
    }

    fn domain(&self) -> &'static str {
        "weather"
    }

    #[named]
    pub async fn get_forecasts(
        &self,
        target: impl Into<HaServiceTarget>,
        forecast_type: ForecastType,
    ) -> HaStateResult<WeatherGetForecastsResponse> {
        let value = self.handler
            .call_service_with_response(
                self.domain(),
                function_name!(),
                EffectStatus::Stable,
                Some(serde_json::json!({ "type": forecast_type.as_str() })),
                Some(target.into().into_json()),
            )
            .await?;

        serde_json::from_value(value).map_err(|e| {
            crate::state::error::CacheLayerError::ParseFailed(format!(
                "Failed to parse weather forecast: {}",
                e
            ))
        })
    }
}
