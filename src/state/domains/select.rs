use crate::state::error::HaStateResult;
use crate::state::service_router::{EffectStatus, ServiceCallHandler};
use crate::state::target::HaServiceTarget;
use function_name::named;
use serde_json::{Value, json};
use std::fmt;
use std::sync::Arc;

use super::domain::{DomainEntity, TryFromAttributes};

/// Attributes of a select entity.
#[derive(Clone)]
pub struct SelectAttributes {
    /// List of available options.
    pub options: Option<Vec<String>>,
    /// Human-readable name.
    pub friendly_name: Option<String>,
}

impl TryFromAttributes for SelectAttributes {
    const EXPECTED_DOMAIN: &'static str = "select";
    type State = String;

    fn try_from_state(state: &str) -> HaStateResult<Self::State> {
        Ok(state.to_string())
    }

    fn try_from_value(attributes: &Value) -> HaStateResult<Self> {
        let options = attributes
            .get("options")
            .and_then(|v| v.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|v| v.as_str().map(String::from))
                    .collect()
            });
        let friendly_name = parse_string!(attributes, friendly_name);

        Ok(Self {
            options,
            friendly_name,
        })
    }
}

impl fmt::Debug for SelectAttributes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut builder = f.debug_struct("SelectAttributes");
        debug_option!(builder, self, options);
        debug_option!(builder, self, friendly_name);
        builder.finish()
    }
}

/// A type alias for a select entity.
pub type SelectEntity = DomainEntity<SelectAttributes>;

/// Service calls for select entities.
pub struct SelectServices {
    handler: Arc<dyn ServiceCallHandler>,
}

impl SelectServices {
    /// Creates a new instance of [`SelectServices`].
    ///
    /// # Arguments
    ///
    /// * `handler` - The service call handler to use.
    pub fn new(handler: Arc<dyn ServiceCallHandler>) -> Self {
        Self { handler }
    }

    fn domain(&self) -> &'static str {
        "select"
    }

    /// Selects a specific option by name.
    ///
    /// # Arguments
    ///
    /// * `target` - The select entity(s) to control.
    /// * `option` - The name of the option to select.
    ///
    /// # Errors
    ///
    /// Returns an error if the service call fails or the option is invalid.
    #[named]
    pub async fn select_option(
        &self,
        target: impl Into<HaServiceTarget>,
        option: &str,
    ) -> HaStateResult<()> {
        let data = json!({
            "option": option
        });

        self.handler
            .call_service(
                self.domain(),
                function_name!(),
                EffectStatus::Stable,
                Some(data),
                Some(target.into().into_json()),
            )
            .await?;
        Ok(())
    }
}
