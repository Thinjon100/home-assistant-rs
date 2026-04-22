use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::transport::error::{HaEngineError, HaResult};

/// The master enum representing all possible incoming JSON messages from Home Assistant.
#[derive(Debug, Deserialize)]
#[serde(tag = "type")]
#[serde(rename_all = "snake_case")]
pub enum HaMessage {
    /// Authentication required message.
    AuthRequired {
        /// HA Version.
        ha_version: String,
    },
    /// Authentication successful message.
    AuthOk {
        /// HA Version.
        ha_version: String,
    },
    /// Authentication failed message.
    AuthInvalid {
        /// Message.
        message: String,
    },
    /// Event message.
    Event(WSEvent),
    /// Result message.
    Result(WSResult),
    /// Unknown message.
    #[serde(untagged)]
    Unknown(Value),
}

/// The payload sent to Home Assistant to authenticate
#[derive(Debug, Serialize)]
pub struct AuthPayload {
    /// Type.
    #[serde(rename = "type")]
    pub msg_type: String,
    /// Access token.
    pub access_token: String,
}

impl AuthPayload {
    /// Creates a new `AuthPayload`.
    pub fn new(token: String) -> Self {
        Self {
            msg_type: "auth".to_string(),
            access_token: token,
        }
    }
}

#[derive(Debug, Deserialize, PartialEq, Clone)]
/// WebSocket event message.
pub struct WSEvent {
    /// ID.
    pub id: u64,
    /// Event.
    pub event: Value,
}

/// WebSocket result message.
#[derive(Debug, Deserialize, PartialEq)]
pub struct WSResult {
    /// ID.
    pub id: u64,
    /// Success.
    pub success: bool,
    /// Result.
    pub result: Option<Value>,
    /// Error.
    pub error: Option<ErrorCode>,
}

impl WSResult {
    /// Checks if the result is successful.
    pub fn is_ok(&self) -> bool {
        self.success
    }

    /// Checks if the result is an error.
    pub fn is_err(&self) -> bool {
        !self.success
    }

    /// Converts the result to a `HaResult`.
    pub fn result(self) -> HaResult<Value> {
        if self.success {
            return Ok(self.result.unwrap_or(Value::Null));
        }
        Err(HaEngineError::ResponseError(self))
    }
}

/// Home Assistant error code.
#[derive(Debug, Deserialize, PartialEq)]
pub struct ErrorCode {
    /// Code.
    pub code: String,
    /// Message.
    pub message: String,
}
