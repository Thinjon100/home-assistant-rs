use crate::state::error::HaStateResult;
use crate::state::service_router::{EffectStatus, ServiceCallHandler};
use crate::state::target::HaServiceTarget;
use function_name::named;
use serde_json::Value;
use std::fmt;
use std::sync::Arc;

use super::domain::{DomainEntity, TryFromAttributes};

/// Represents the state of a switch entity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SwitchState {
    /// The switch is on.
    On,
    /// The switch is off.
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

/// Represents the device class of a switch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SwitchDeviceClass {
    /// The device is a wall outlet.
    Outlet,
    /// The device is a generic switch.
    Switch,
    /// Unknown or custom device class.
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

/// Attributes of a switch entity.
#[derive(Clone)]
pub struct SwitchAttributes {
    /// Human-readable name.
    pub friendly_name: Option<String>,
    /// The device class of the switch.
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

/// A type alias for a switch entity.
pub type SwitchEntity = DomainEntity<SwitchAttributes>;

/// Service calls for switch entities.
pub struct SwitchServices {
    handler: Arc<dyn ServiceCallHandler>,
}

impl SwitchServices {
    /// Creates a new instance of [`SwitchServices`].
    ///
    /// # Arguments
    ///
    /// * `handler` - The service call handler to use.
    pub fn new(handler: Arc<dyn ServiceCallHandler>) -> Self {
        Self { handler }
    }

    fn domain(&self) -> &'static str {
        "switch"
    }

    /// Turns the switch on.
    ///
    /// # Arguments
    ///
    /// * `target` - The switch entity(s) to turn on.
    ///
    /// # Errors
    ///
    /// Returns an error if the service call fails.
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

    /// Turns the switch off.
    ///
    /// # Arguments
    ///
    /// * `target` - The switch entity(s) to turn off.
    ///
    /// # Errors
    ///
    /// Returns an error if the service call fails.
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

    /// Toggles the switch's state.
    ///
    /// # Arguments
    ///
    /// * `target` - The switch entity(s) to toggle.
    ///
    /// # Errors
    ///
    /// Returns an error if the service call fails.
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
