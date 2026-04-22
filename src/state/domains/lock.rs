use crate::state::error::HaStateResult;
use crate::state::service_router::{EffectStatus, ServiceCallHandler};
use crate::state::target::HaServiceTarget;
use function_name::named;
use serde::Deserialize;
use serde_json::{json, Value};
use std::fmt;
use std::sync::Arc;

use super::domain::{DomainEntity, TryFromAttributes};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LockState {
    Locked,
    Unlocked,
    Jammed,
    Locking,
    Unlocking,
    Open,
    Opening,
}

impl From<&str> for LockState {
    fn from(s: &str) -> Self {
        match s {
            "locked" => Self::Locked,
            "unlocked" => Self::Unlocked,
            "jammed" => Self::Jammed,
            "locking" => Self::Locking,
            "unlocking" => Self::Unlocking,
            "open" => Self::Open,
            "opening" => Self::Opening,
            _ => Self::Unlocked, // Fallback
        }
    }
}

pub struct LockEntityFeature;
impl LockEntityFeature {
    pub const OPEN: u32 = 1;
}

#[derive(Clone)]
pub struct LockAttributes {
    pub friendly_name: Option<String>,
    pub changed_by: Option<String>,
    pub code_format: Option<String>,
    pub supported_features: u32,
}

impl TryFromAttributes for LockAttributes {
    const EXPECTED_DOMAIN: &'static str = "lock";
    type State = LockState;

    fn try_from_state(state: &str) -> HaStateResult<Self::State> {
        Ok(LockState::from(state))
    }

    fn try_from_value(attributes: &Value) -> HaStateResult<Self> {
        let friendly_name = parse_string!(attributes, friendly_name);
        let changed_by = parse_string!(attributes, changed_by);
        let code_format = parse_string!(attributes, code_format);

        let supported_features = attributes
            .get("supported_features")
            .and_then(|v| v.as_u64())
            .unwrap_or(0) as u32;

        Ok(Self {
            friendly_name,
            changed_by,
            code_format,
            supported_features,
        })
    }
}

impl fmt::Debug for LockAttributes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut builder = f.debug_struct("LockAttributes");
        debug_option!(builder, self, friendly_name);
        debug_option!(builder, self, changed_by);
        debug_option!(builder, self, code_format);
        builder.field("supported_features", &self.supported_features);
        builder.finish()
    }
}

pub type LockEntity = DomainEntity<LockAttributes>;

pub struct LockServices {
    handler: Arc<dyn ServiceCallHandler>,
}

impl LockServices {
    pub fn new(handler: Arc<dyn ServiceCallHandler>) -> Self {
        Self { handler }
    }

    fn domain(&self) -> &'static str {
        "lock"
    }

    #[named]
    pub async fn lock(
        &self,
        target: impl Into<HaServiceTarget>,
        code: Option<&str>,
    ) -> HaStateResult<()> {
        let mut data = serde_json::Map::new();
        if let Some(c) = code {
            data.insert("code".to_string(), json!(c));
        }

        self.handler
            .call_service(
                self.domain(),
                function_name!(),
                EffectStatus::Stable,
                Some(Value::Object(data)),
                Some(target.into().into_json()),
            )
            .await?;
        Ok(())
    }

    #[named]
    pub async fn unlock(
        &self,
        target: impl Into<HaServiceTarget>,
        code: Option<&str>,
    ) -> HaStateResult<()> {
        let mut data = serde_json::Map::new();
        if let Some(c) = code {
            data.insert("code".to_string(), json!(c));
        }

        self.handler
            .call_service(
                self.domain(),
                function_name!(),
                EffectStatus::Stable,
                Some(Value::Object(data)),
                Some(target.into().into_json()),
            )
            .await?;
        Ok(())
    }

    #[named]
    pub async fn open(
        &self,
        target: impl Into<HaServiceTarget>,
        code: Option<&str>,
    ) -> HaStateResult<()> {
        let mut data = serde_json::Map::new();
        if let Some(c) = code {
            data.insert("code".to_string(), json!(c));
        }

        self.handler
            .call_service(
                self.domain(),
                function_name!(),
                EffectStatus::Stable,
                Some(Value::Object(data)),
                Some(target.into().into_json()),
            )
            .await?;
        Ok(())
    }
}
