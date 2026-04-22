use serde_json::{json, Value};
use std::fmt;
use std::sync::Arc;

use crate::state::error::{CacheLayerError, HaStateResult};
use crate::state::service_router::{EffectStatus, ServiceCallHandler};
use crate::state::target::HaServiceTarget;
use function_name::named;

use super::domain::{DomainEntity, TryFromAttributes};

/// Attributes of an input number entity.
#[derive(Clone)]
pub struct InputNumberAttributes {
    /// Human-readable name.
    pub friendly_name: Option<String>,
    /// Minimum value allowed.
    pub min: Option<f64>,
    /// Maximum value allowed.
    pub max: Option<f64>,
    /// Increment/decrement step.
    pub step: Option<f64>,
    /// Unit of measurement (e.g., "%", "°C").
    pub unit_of_measurement: Option<String>,
    /// UI display mode (e.g., "slider" or "box").
    pub mode: Option<String>,
    /// Icon to display in the UI.
    pub icon: Option<String>,
}

impl TryFromAttributes for InputNumberAttributes {
    const EXPECTED_DOMAIN: &'static str = "input_number";
    type State = f64;

    fn try_from_state(state: &str) -> HaStateResult<Self::State> {
        state
            .parse::<f64>()
            .map_err(|_| CacheLayerError::InvalidState(state.to_string()))
    }

    fn try_from_value(attributes: &Value) -> HaStateResult<Self> {
        let friendly_name = parse_string!(attributes, friendly_name);
        let min = parse_f64!(attributes, min);
        let max = parse_f64!(attributes, max);
        let step = parse_f64!(attributes, step);
        let unit_of_measurement = parse_string!(attributes, unit_of_measurement);
        let mode = parse_string!(attributes, mode);
        let icon = parse_string!(attributes, icon);

        Ok(Self {
            friendly_name,
            min,
            max,
            step,
            unit_of_measurement,
            mode,
            icon,
        })
    }
}

impl fmt::Debug for InputNumberAttributes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut builder = f.debug_struct("InputNumberAttributes");
        debug_option!(builder, self, friendly_name);
        debug_option!(builder, self, min);
        debug_option!(builder, self, max);
        debug_option!(builder, self, step);
        debug_option!(builder, self, unit_of_measurement);
        debug_option!(builder, self, mode);
        debug_option!(builder, self, icon);
        builder.finish()
    }
}

/// A type alias for an input number entity.
pub type InputNumberEntity = DomainEntity<InputNumberAttributes>;

/// Service calls for input number entities.
pub struct InputNumberServices {
    handler: Arc<dyn ServiceCallHandler>,
}

impl InputNumberServices {
    /// Creates a new instance of [`InputNumberServices`].
    ///
    /// # Arguments
    ///
    /// * `handler` - The service call handler to use.
    pub fn new(handler: Arc<dyn ServiceCallHandler>) -> Self {
        Self { handler }
    }

    fn domain(&self) -> &'static str {
        "input_number"
    }

    /// Sets the value of the input number.
    ///
    /// # Arguments
    ///
    /// * `target` - The input number entity(s) to control.
    /// * `value` - The numeric value to set.
    ///
    /// # Errors
    ///
    /// Returns an error if the service call fails or the value is out of range.
    #[named]
    pub async fn set_value(
        &self,
        target: impl Into<HaServiceTarget>,
        value: f64,
    ) -> HaStateResult<()> {
        self.handler
            .call_service(
                self.domain(),
                function_name!(),
                EffectStatus::Stable,
                Some(json!({ "value": value })),
                Some(target.into().into_json()),
            )
            .await?;
        Ok(())
    }

    /// Increments the input number by its defined step.
    ///
    /// # Arguments
    ///
    /// * `target` - The input number entity(s) to increment.
    ///
    /// # Errors
    ///
    /// Returns an error if the service call fails.
    #[named]
    pub async fn increment(&self, target: impl Into<HaServiceTarget>) -> HaStateResult<()> {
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

    /// Decrements the input number by its defined step.
    ///
    /// # Arguments
    ///
    /// * `target` - The input number entity(s) to decrement.
    ///
    /// # Errors
    ///
    /// Returns an error if the service call fails.
    #[named]
    pub async fn decrement(&self, target: impl Into<HaServiceTarget>) -> HaStateResult<()> {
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
