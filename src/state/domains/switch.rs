use crate::state::error::HaStateResult;
use crate::state::service_router::{EffectStatus, ServiceCallHandler};
use crate::state::target::HaServiceTarget;
use function_name::named;
use serde_json::Value;
use std::fmt;
use std::sync::Arc;

use super::domain::{DomainEntity, TryFromAttributes};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SwitchState {
    On,
    Off,
}

impl From<&str> for SwitchState {
    fn from(s: &str) -> Self {
        match s {
            "on" => Self::On,
            _ => Self::Off,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SwitchDeviceClass {
    Outlet,
    Switch,
    Unknown(String),
}

impl From<&str> for SwitchDeviceClass {
    fn from(s: &str) -> Self {
        match s {
            "outlet" => Self::Outlet,
            "switch" => Self::Switch,
            _ => Self::Unknown(s.to_string()),
        }
    }
}

#[derive(Clone)]
pub struct SwitchAttributes {
    pub friendly_name: Option<String>,
    pub device_class: Option<SwitchDeviceClass>,
}

impl TryFromAttributes for SwitchAttributes {
    const EXPECTED_DOMAIN: &'static str = "switch";
    type State = SwitchState;

    fn try_from_state(state: &str) -> HaStateResult<Self::State> {
        Ok(SwitchState::from(state))
    }

    fn try_from_value(attributes: &Value) -> HaStateResult<Self> {
        let friendly_name = parse_string!(attributes, friendly_name);
        let device_class = parse_enum!(attributes, device_class);

        Ok(Self {
            friendly_name,
            device_class,
        })
    }
}

impl fmt::Debug for SwitchAttributes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut builder = f.debug_struct("SwitchAttributes");
        debug_option!(builder, self, friendly_name);
        debug_option!(builder, self, device_class);
        builder.finish()
    }
}

pub type SwitchEntity = DomainEntity<SwitchAttributes>;

pub struct SwitchServices {
    handler: Arc<dyn ServiceCallHandler>,
}

impl SwitchServices {
    pub fn new(handler: Arc<dyn ServiceCallHandler>) -> Self {
        Self { handler }
    }

    fn domain(&self) -> &'static str {
        "switch"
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
}
