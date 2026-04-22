use serde::Serialize;
use serde_json::Value;
use std::sync::Arc;

use crate::state::error::HaStateResult;
use crate::state::service_router::{EffectStatus, ServiceCallHandler};

/// A builder for constructing rich Home Assistant notifications.
///
/// This struct uses a fluent builder pattern to allow for easy construction of
/// complex notifications with titles, targets, and platform-specific data.
#[derive(Debug, Clone, Default, Serialize)]
pub struct NotifyMessage {
    /// The main text content of the notification.
    pub message: String,

    /// An optional bold title to display above the message.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,

    /// Optional target strings (used by some platforms like SMS, email, or specific app users).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target: Option<Vec<String>>,

    /// Platform-specific metadata (e.g., action buttons, images, or priority levels).
    /// This is passed as a raw JSON value to support any platform's specific schema.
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

/// Service calls for the notification domain.
///
/// Note: Unlike most domains, `notify` uses dynamically generated service names
/// based on the configured notifiers in Home Assistant (e.g., `mobile_app_my_phone`).
pub struct NotifyServices {
    handler: Arc<dyn ServiceCallHandler>,
}

impl NotifyServices {
    /// Creates a new instance of [`NotifyServices`].
    ///
    /// # Arguments
    ///
    /// * `handler` - The service call handler to use.
    pub fn new(handler: Arc<dyn ServiceCallHandler>) -> Self {
        Self { handler }
    }

    /// Sends a notification using a specific notifier service.
    ///
    /// # Arguments
    ///
    /// * `notifier_name` - The name of the notifier service (e.g., "mobile_app_iphone").
    /// * `message` - The [`NotifyMessage`] to send.
    ///
    /// # Errors
    ///
    /// Returns an error if the service call fails.
    ///
    /// # Example
    ///
    /// ```rust
    /// let msg = NotifyMessage::new("Motion detected!")
    ///     .title("Security Alert");
    /// services.notify().send("mobile_app_phone", msg).await?;
    /// ```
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
