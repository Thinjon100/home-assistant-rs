use serde_json::Value;
use std::fmt;

use crate::state::{
    error::HaStateResult,
    service_router::EffectStatus,
    target::HaServiceTarget,
};
use function_name::named;

use super::domain::{DomainEntity, TryFromAttributes};

/// The state of an input boolean entity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputBooleanState {
    /// The input boolean is on.
    On,
    /// The input boolean is off.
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

/// Attributes of an input boolean entity.
#[derive(Clone)]
pub struct InputBooleanAttributes {
    /// Human-readable name.
    pub friendly_name: Option<String>,
    /// Icon to display in the UI.
    pub icon: Option<String>,
    /// Whether the entity is editable via the UI.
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

/// A type alias for an input boolean entity.
pub type InputBooleanEntity = DomainEntity<InputBooleanAttributes>;

define_services!(
    /// Service calls for input boolean entities.
    InputBooleanServices,
    "input_boolean"
);

impl InputBooleanServices {

    /// Turns the input boolean on.
    ///
    /// # Arguments
    ///
    /// * `target` - The input boolean entity(s) to turn on.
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

    /// Turns the input boolean off.
    ///
    /// # Arguments
    ///
    /// * `target` - The input boolean entity(s) to turn off.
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

    /// Toggles the input boolean's state.
    ///
    /// # Arguments
    ///
    /// * `target` - The input boolean entity(s) to toggle.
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

    /// Reloads the input boolean configuration from YAML.
    ///
    /// # Errors
    ///
    /// Returns an error if the service call fails.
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
