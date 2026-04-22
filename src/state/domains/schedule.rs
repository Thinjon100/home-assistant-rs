use serde_json::Value;
use std::fmt;

use super::domain::{DomainEntity, TryFromAttributes};
use crate::state::error::HaStateResult;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScheduleState {
    On,
    Off,
}

impl From<&str> for ScheduleState {
    fn from(s: &str) -> Self {
        match s {
            "on" => Self::On,
            _ => Self::Off,
        }
    }
}

#[derive(Clone)]
pub struct ScheduleAttributes {
    pub friendly_name: Option<String>,
    pub icon: Option<String>,
}

impl TryFromAttributes for ScheduleAttributes {
    const EXPECTED_DOMAIN: &'static str = "schedule";
    type State = ScheduleState;

    fn try_from_state(state: &str) -> HaStateResult<Self::State> {
        Ok(ScheduleState::from(state))
    }

    fn try_from_value(attributes: &Value) -> HaStateResult<Self> {
        let friendly_name = parse_string!(attributes, friendly_name);
        let icon = parse_string!(attributes, icon);

        Ok(Self {
            friendly_name,
            icon,
        })
    }
}

impl fmt::Debug for ScheduleAttributes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut builder = f.debug_struct("ScheduleAttributes");
        debug_option!(builder, self, friendly_name);
        debug_option!(builder, self, icon);
        builder.finish()
    }
}

pub type ScheduleEntity = DomainEntity<ScheduleAttributes>;
