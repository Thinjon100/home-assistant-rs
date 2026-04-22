use crate::state::error::HaStateResult;
use crate::state::service_router::{EffectStatus, ServiceCallHandler};
use crate::state::target::HaServiceTarget;
use function_name::named;
use serde_json::Value;
use std::fmt;
use std::sync::Arc;

use super::domain::{DomainEntity, TryFromAttributes};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputBooleanState {
    On,
    Off,
}

impl From<&str> for InputBooleanState {
    fn from(s: &str) -> Self {
        match s {
            "on" => Self::On,
            _ => Self::Off,
        }
    }
}

#[derive(Clone)]
pub struct InputBooleanAttributes {
    pub friendly_name: Option<String>,
    pub icon: Option<String>,
    pub editable: Option<bool>,
}

impl TryFromAttributes for InputBooleanAttributes {
    const EXPECTED_DOMAIN: &'static str = "input_boolean";
    type State = InputBooleanState;

    fn try_from_state(state: &str) -> HaStateResult<Self::State> {
        Ok(InputBooleanState::from(state))
    }

    fn try_from_value(attributes: &Value) -> HaStateResult<Self> {
        let friendly_name = parse_string!(attributes, friendly_name);
        let icon = parse_string!(attributes, icon);
        let editable = attributes.get("editable").and_then(|v| v.as_bool());

        Ok(Self {
            friendly_name,
            icon,
            editable,
        })
    }
}

impl fmt::Debug for InputBooleanAttributes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut builder = f.debug_struct("InputBooleanAttributes");
        debug_option!(builder, self, friendly_name);
        debug_option!(builder, self, icon);
        debug_option!(builder, self, editable);
        builder.finish()
    }
}

pub type InputBooleanEntity = DomainEntity<InputBooleanAttributes>;

pub struct InputBooleanServices {
    handler: Arc<dyn ServiceCallHandler>,
}

impl InputBooleanServices {
    pub fn new(handler: Arc<dyn ServiceCallHandler>) -> Self {
        Self { handler }
    }

    fn domain(&self) -> &'static str {
        "input_boolean"
    }

    #[named]
    pub async fn turn_on(&self, target: impl Into<HaServiceTarget>) -> HaStateResult<()> {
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

    #[named]
    pub async fn reload(&self) -> HaStateResult<()> {
        self.handler
            .call_service(
                self.domain(),
                function_name!(),
                EffectStatus::Stable,
                None,
                None,
            )
            .await?;
        Ok(())
    }
}
