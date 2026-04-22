use serde_json::{Value, json};
use std::fmt;
use std::sync::Arc;

use crate::state::error::HaStateResult;
use crate::state::service_router::{EffectStatus, ServiceCallHandler};
use crate::state::target::HaServiceTarget;
use function_name::named;

use super::domain::{DomainEntity, TryFromAttributes};

/// Attributes of an input text entity.
#[derive(Clone)]
pub struct InputTextAttributes {
    /// Human-readable name.
    pub friendly_name: Option<String>,
    /// Minimum character length.
    pub min: Option<i64>,
    /// Maximum character length.
    pub max: Option<i64>,
    /// Regex pattern for validation.
    pub pattern: Option<String>,
    /// UI display mode (e.g., "text" or "password").
    pub mode: Option<String>,
    /// Icon to display in the UI.
    pub icon: Option<String>,
}

impl TryFromAttributes for InputTextAttributes {
    const EXPECTED_DOMAIN: &'static str = "input_text";
    type State = String;

    fn try_from_state(state: &str) -> HaStateResult<Self::State> {
        Ok(state.to_string())
    }

    fn try_from_value(attributes: &Value) -> HaStateResult<Self> {
        let friendly_name = parse_string!(attributes, friendly_name);
        let min = parse_f64!(attributes, min);
        let max = parse_f64!(attributes, max);
        let pattern = parse_string!(attributes, pattern);
        let mode = parse_string!(attributes, mode);
        let icon = parse_string!(attributes, icon);

        Ok(Self {
            friendly_name,
            min: min.map(|v| v as i64),
            max: max.map(|v| v as i64),
            pattern,
            mode,
            icon,
        })
    }
}

impl fmt::Debug for InputTextAttributes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut builder = f.debug_struct("InputTextAttributes");
        debug_option!(builder, self, friendly_name);
        debug_option!(builder, self, min);
        debug_option!(builder, self, max);
        debug_option!(builder, self, pattern);
        debug_option!(builder, self, mode);
        debug_option!(builder, self, icon);
        builder.finish()
    }
}

/// A type alias for an input text entity.
pub type InputTextEntity = DomainEntity<InputTextAttributes>;

/// Service calls for input text entities.
pub struct InputTextServices {
    handler: Arc<dyn ServiceCallHandler>,
}

impl InputTextServices {
    /// Creates a new instance of [`InputTextServices`].
    ///
    /// # Arguments
    ///
    /// * `handler` - The service call handler to use.
    pub fn new(handler: Arc<dyn ServiceCallHandler>) -> Self {
        Self { handler }
    }

    fn domain(&self) -> &'static str {
        "input_text"
    }

    /// Sets the value of the input text.
    ///
    /// # Arguments
    ///
    /// * `target` - The input text entity(s) to control.
    /// * `value` - The text string to set.
    ///
    /// # Errors
    ///
    /// Returns an error if the service call fails or the value violates validation rules.
    #[named]
    pub async fn set_value(
        &self,
        target: impl Into<HaServiceTarget>,
        value: &str,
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
}
