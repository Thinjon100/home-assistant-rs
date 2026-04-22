use serde_json::{Value, json};
use std::fmt;
use std::sync::Arc;

use crate::state::error::HaStateResult;
use crate::state::service_router::{EffectStatus, ServiceCallHandler};
use crate::state::target::HaServiceTarget;
use function_name::named;

use super::domain::{DomainEntity, TryFromAttributes};

#[derive(Clone)]
pub struct InputSelectAttributes {
    pub options: Vec<String>,
    pub friendly_name: Option<String>,
    pub icon: Option<String>,
}

impl TryFromAttributes for InputSelectAttributes {
    const EXPECTED_DOMAIN: &'static str = "input_select";
    type State = String;

    fn try_from_state(state: &str) -> HaStateResult<Self::State> {
        Ok(state.to_string())
    }

    fn try_from_value(attributes: &Value) -> HaStateResult<Self> {
        let friendly_name = parse_string!(attributes, friendly_name);
        let options = parse_string_vec!(attributes, options);
        let icon = parse_string!(attributes, icon);

        Ok(Self {
            friendly_name,
            options,
            icon,
        })
    }
}

impl fmt::Debug for InputSelectAttributes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut builder = f.debug_struct("InputSelectAttributes");
        debug_option!(builder, self, friendly_name);
        debug_vec!(builder, self, options);
        debug_option!(builder, self, icon);
        builder.finish()
    }
}

pub type InputSelectEntity = DomainEntity<InputSelectAttributes>;

pub struct InputSelectServices {
    handler: Arc<dyn ServiceCallHandler>,
}

impl InputSelectServices {
    pub fn new(handler: Arc<dyn ServiceCallHandler>) -> Self {
        Self { handler }
    }

    fn domain(&self) -> &'static str {
        "input_select"
    }

    #[named]
    pub async fn select_option(
        &self,
        target: impl Into<HaServiceTarget>,
        option: &str,
    ) -> HaStateResult<()> {
        self.handler
            .call_service(
                self.domain(),
                function_name!(),
                EffectStatus::Stable,
                Some(json!({ "option": option })),
                Some(target.into().into_json()),
            )
            .await?;
        Ok(())
    }

    #[named]
    pub async fn select_next(
        &self,
        target: impl Into<HaServiceTarget>,
        cycle: bool,
    ) -> HaStateResult<()> {
        self.handler
            .call_service(
                self.domain(),
                function_name!(),
                EffectStatus::Stable,
                Some(json!({ "cycle": cycle })),
                Some(target.into().into_json()),
            )
            .await?;
        Ok(())
    }

    #[named]
    pub async fn select_prev(
        &self,
        target: impl Into<HaServiceTarget>,
        cycle: bool,
    ) -> HaStateResult<()> {
        self.handler
            .call_service(
                self.domain(),
                function_name!(),
                EffectStatus::Stable,
                Some(json!({ "cycle": cycle })),
                Some(target.into().into_json()),
            )
            .await?;
        Ok(())
    }

    #[named]
    pub async fn select_first(&self, target: impl Into<HaServiceTarget>) -> HaStateResult<()> {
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
    pub async fn select_last(&self, target: impl Into<HaServiceTarget>) -> HaStateResult<()> {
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
