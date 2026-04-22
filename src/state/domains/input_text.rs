use serde_json::{Value, json};
use std::fmt;
use std::sync::Arc;

use crate::state::error::HaStateResult;
use crate::state::service_router::{EffectStatus, ServiceCallHandler};
use crate::state::target::HaServiceTarget;
use function_name::named;

use super::domain::{DomainEntity, TryFromAttributes};

#[derive(Clone)]
pub struct InputTextAttributes {
    pub friendly_name: Option<String>,
    pub min: Option<i64>,
    pub max: Option<i64>,
    pub pattern: Option<String>,
    pub mode: Option<String>, // "text" or "password"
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

pub type InputTextEntity = DomainEntity<InputTextAttributes>;

pub struct InputTextServices {
    handler: Arc<dyn ServiceCallHandler>,
}

impl InputTextServices {
    pub fn new(handler: Arc<dyn ServiceCallHandler>) -> Self {
        Self { handler }
    }

    fn domain(&self) -> &'static str {
        "input_text"
    }

    #[named]
    pub async fn set_value(
        &self,
        target: impl Into<HaServiceTarget>,
        value: &str, // Accepting a string reference here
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
