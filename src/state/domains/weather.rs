use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::fmt;

use crate::state::{
    error::HaStateResult,
    target::HaServiceTarget,
};
use function_name::named;

use super::domain::{DomainEntity, TryFromAttributes};

/// Represents the current weather condition.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
#[serde(from = "String")]
pub enum WeatherCondition {
    /// Nighttime with clear skies.
    ClearNight,
    /// Cloudy skies.
    Cloudy,
    /// Exceptional weather conditions.
    Exceptional,
    /// Foggy conditions.
    Fog,
    /// Hailing.
    Hail,
    /// Thunderstorms.
    Lightning,
    /// Thunderstorms with rain.
    LightningRainy,
    /// Partly cloudy skies.
    PartlyCloudy,
    /// Heavy rain/pouring.
    Pouring,
    /// Rainy conditions.
    Rainy,
    /// Snowy conditions.
    Snowy,
    /// Mixed snow and rain.
    SnowyRainy,
    /// Sunny skies.
    Sunny,
    /// Windy conditions.
    Windy,
    /// Windy with varying conditions.
    WindyVariant,
    /// Unknown weather condition.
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

define_features!(WeatherEntityFeature, WeatherAttributes, {
    /// Entity supports daily forecasts.
    FORECAST_DAILY = 1 => supports_forecast_daily,
    /// Entity supports hourly forecasts.
    FORECAST_HOURLY = 2 => supports_forecast_hourly,
    /// Entity supports twice-daily forecasts.
    FORECAST_TWICE_DAILY = 4 => supports_forecast_twice_daily,
});

/// Attributes of a weather entity.
#[derive(Clone, Serialize, Deserialize, PartialEq)]
pub struct WeatherAttributes {
    /// Human-readable name.
    pub friendly_name: Option<String>,
    /// Bitmask of supported features.
    pub supported_features: WeatherEntityFeature,
    /// Current temperature.
    pub temperature: Option<f64>,
    /// Unit of temperature (e.g., "°C", "°F").
    pub temperature_unit: Option<String>,
    /// Relative humidity percentage.
    pub humidity: Option<f64>,
    /// Atmospheric pressure.
    pub pressure: Option<f64>,
    /// Unit of pressure (e.g., "hPa", "inHg").
    pub pressure_unit: Option<String>,
    /// Wind speed.
    pub wind_speed: Option<f64>,
    /// Unit of wind speed (e.g., "km/h", "mph").
    pub wind_speed_unit: Option<String>,
    /// Wind bearing in degrees.
    pub wind_bearing: Option<f64>,
    /// Wind gust speed.
    pub wind_gust_speed: Option<f64>,
    /// Visibility distance.
    pub visibility: Option<f64>,
    /// Unit of visibility (e.g., "km", "mi").
    pub visibility_unit: Option<String>,
    /// Unit of precipitation (e.g., "mm", "in").
    pub precipitation_unit: Option<String>,
    /// Ozone level.
    pub ozone: Option<f64>,
    /// Cloud coverage percentage.
    pub cloud_coverage: Option<f64>,
    /// UV index.
    pub uv_index: Option<f64>,
    /// "Feels like" temperature.
    pub apparent_temperature: Option<f64>,
    /// Dew point temperature.
    pub dew_point: Option<f64>,
    /// Data attribution string.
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
        let supported_features = WeatherEntityFeature::from_json(attributes);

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

/// A type alias for a weather entity.
pub type WeatherEntity = DomainEntity<WeatherAttributes>;

/// The type of forecast to request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ForecastType {
    /// One forecast per day.
    Daily,
    /// One forecast per hour.
    Hourly,
    /// Two forecasts per day (Day/Night).
    TwiceDaily,
}

impl ForecastType {
    /// Returns the string representation of the forecast type.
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

/// Represents a single forecast period.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ForecastItem {
    /// Timestamp of the forecast.
    pub datetime: String,
    /// Predicted weather condition.
    pub condition: WeatherCondition,
    /// Predicted high temperature.
    pub temperature: f64,
    /// Predicted low temperature.
    pub templow: Option<f64>,
    /// Predicted atmospheric pressure.
    pub pressure: Option<f64>,
    /// Predicted cloud coverage percentage.
    pub cloud_coverage: Option<f64>,
    /// Predicted wind speed.
    pub wind_speed: Option<f64>,
    /// Predicted wind bearing.
    pub wind_bearing: Option<f64>,
    /// Predicted UV index.
    pub uv_index: Option<f64>,
    /// Probability of precipitation (0-100).
    pub precipitation_probability: Option<f64>,
    /// Predicted precipitation amount.
    pub precipitation: Option<f64>,
    /// Predicted dew point.
    pub dew_point: Option<f64>,
    /// Predicted wind gust speed.
    pub wind_gust_speed: Option<f64>,
    /// Predicted humidity percentage.
    pub humidity: Option<f64>,
    /// Predicted apparent temperature.
    pub apparent_temperature: Option<f64>,
}

/// Response from the `get_forecasts` service.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ForecastResponse {
    /// List of forecast items.
    pub forecast: Vec<ForecastItem>,
}

define_services!(
    /// Service calls for weather entities.
    WeatherServices,
    "weather"
);

/// A map of entity IDs to their respective forecast responses.
pub type WeatherGetForecastsResponse = HashMap<String, ForecastResponse>;

impl WeatherServices {

    /// Requests weather forecasts for the targeted entities.
    ///
    /// # Arguments
    ///
    /// * `target` - The weather entity(s) to get forecasts for.
    /// * `forecast_type` - The type of forecast (Daily, Hourly, etc.).
    ///
    /// # Errors
    ///
    /// Returns an error if the service call fails or the response cannot be parsed.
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

impl Default for WeatherAttributes {
    fn default() -> Self {
        Self {
            friendly_name: None,
            supported_features: WeatherEntityFeature::empty(),
            temperature: None,
            temperature_unit: None,
            humidity: None,
            pressure: None,
            pressure_unit: None,
            wind_speed: None,
            wind_speed_unit: None,
            wind_bearing: None,
            wind_gust_speed: None,
            visibility: None,
            visibility_unit: None,
            precipitation_unit: None,
            ozone: None,
            cloud_coverage: None,
            uv_index: None,
            apparent_temperature: None,
            dew_point: None,
            attribution: None,
        }
    }
}

#[cfg(all(test, feature = "test-util"))]
mod tests {
    use super::*;
    use crate::test_utils::DomainTestHarness;
    use serde_json::json;

    #[test]
    fn test_weather_domain() {
        DomainTestHarness::<WeatherAttributes>::new()
            .test_state("sunny", WeatherCondition::Sunny)
            .test_state("partlycloudy", WeatherCondition::PartlyCloudy)
            .test_attributes(
                json!({
                    "friendly_name": "Tether Trail Weather",
                    "temperature": 18.5,
                    "humidity": 65.0,
                    "supported_features": 3 // DAILY + HOURLY
                }),
                WeatherAttributes {
                    friendly_name: Some("Tether Trail Weather".to_string()),
                    temperature: Some(18.5),
                    humidity: Some(65.0),
                    supported_features: WeatherEntityFeature::FORECAST_DAILY
                        | WeatherEntityFeature::FORECAST_HOURLY,
                    ..Default::default()
                },
            )
            .test_full_entity("weather.tether_trail", "sunny", json!({}))
            .test_wrong_domain("light.kitchen");
    }
}
