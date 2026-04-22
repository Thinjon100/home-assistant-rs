use crate::state::error::HaStateResult;
use crate::state::service_router::{EffectStatus, ServiceCallHandler};
use crate::state::target::HaServiceTarget;
use function_name::named;
use serde_json::{Value, json};
use std::fmt;
use std::sync::Arc;

use super::domain::{DomainEntity, TryFromAttributes};

/// Represents the state of a lock entity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum LockState {
    /// The lock is securely locked.
    Locked,
    /// The lock is unlocked.
    Unlocked,
    /// The lock mechanism is jammed.
    Jammed,
    /// The lock is currently in the process of locking.
    Locking,
    /// The lock is currently in the process of unlocking.
    Unlocking,
    /// The lock is open (e.g., a latch).
    Open,
    /// The lock is currently in the process of opening.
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

define_features!(LockEntityFeature, LockAttributes, {
    /// Lock supports being opened via automation
    OPEN = 1 => supports_open,
});

/// Attributes of a lock entity.
#[derive(Clone)]
pub struct LockAttributes {
    /// Human-readable name.
    pub friendly_name: Option<String>,
    /// Entity that last changed the lock state.
    pub changed_by: Option<String>,
    /// Format of the code required (e.g., "Number").
    pub code_format: Option<String>,
    /// Bitmask of supported features.
    pub supported_features: LockEntityFeature,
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
        let supported_features = LockEntityFeature::from_json(attributes);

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

/// A type alias for a lock entity.
pub type LockEntity = DomainEntity<LockAttributes>;

/// Service calls for lock entities.
pub struct LockServices {
    handler: Arc<dyn ServiceCallHandler>,
}

impl LockServices {
    /// Creates a new instance of [`LockServices`].
    ///
    /// # Arguments
    ///
    /// * `handler` - The service call handler to use.
    pub fn new(handler: Arc<dyn ServiceCallHandler>) -> Self {
        Self { handler }
    }

    fn domain(&self) -> &'static str {
        "lock"
    }

    /// Locks the lock.
    ///
    /// # Arguments
    ///
    /// * `target` - The lock entity(s) to lock.
    /// * `code` - An optional code if the lock requires one.
    ///
    /// # Errors
    ///
    /// Returns an error if the service call fails or the code is incorrect.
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

    /// Unlocks the lock.
    ///
    /// # Arguments
    ///
    /// * `target` - The lock entity(s) to unlock.
    /// * `code` - An optional code if the lock requires one.
    ///
    /// # Errors
    ///
    /// Returns an error if the service call fails or the code is incorrect.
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

    /// Opens the lock.
    ///
    /// # Arguments
    ///
    /// * `target` - The lock entity(s) to open.
    /// * `code` - An optional code if the lock requires one.
    ///
    /// # Errors
    ///
    /// Returns an error if the service call fails or the code is incorrect.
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
