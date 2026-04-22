use serde::Serialize;
use serde_json::Value;
use std::sync::Arc;

use crate::state::error::HaStateResult;
use crate::state::service_router::{EffectStatus, ServiceCallHandler};

/// A builder for constructing rich Home Assistant notifications.
#[derive(Debug, Clone, Default, Serialize)]
pub struct NotifyMessage {
    pub message: String,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub target: Option<Vec<String>>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<Value>,
}

impl NotifyMessage {
    /// Creates a new notification with just a message.
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            ..Default::default()
        }
    }

    /// Adds a bold title above the message.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Appends target strings (used by some integrations like SMS or email).
    pub fn target(mut self, targets: Vec<impl Into<String>>) -> Self {
        self.target = Some(targets.into_iter().map(|t| t.into()).collect());
        self
    }

    /// Injects platform-specific data (e.g., action buttons, images, TTL).
    pub fn data(mut self, data: Value) -> Self {
        self.data = Some(data);
        self
    }
}

/// Note: This domain is different from others. It doesn't have entities.
/// It has services that are dynamically generated based on the notifier name.

pub struct NotifyServices {
    handler: Arc<dyn ServiceCallHandler>,
}

impl NotifyServices {
    pub fn new(handler: Arc<dyn ServiceCallHandler>) -> Self {
        Self { handler }
    }

    /// Sends a notification using a dynamically generated service name.
    ///
    /// # Example
    /// `services.notify().send("mobile_app_pixel_10_pro", msg).await;`
    pub async fn send(&self, notifier_name: &str, message: NotifyMessage) -> HaStateResult<()> {
        let payload = serde_json::to_value(message).unwrap();

        self.handler
            .call_service(
                "notify",
                notifier_name, // The dynamically generated service name!
                EffectStatus::Stable,
                Some(payload),
                None, // Notifications typically don't use entity targets
            )
            .await?;

        Ok(())
    }
}
