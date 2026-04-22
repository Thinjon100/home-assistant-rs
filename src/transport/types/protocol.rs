use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::transport::error::{HaEngineError, HaResult};

/// The master enum representing all possible incoming JSON messages from Home Assistant.
#[derive(Debug, Deserialize)]
#[serde(tag = "type")]
#[serde(rename_all = "snake_case")]
pub enum HaMessage {
    AuthRequired {
        ha_version: String,
    },
    AuthOk {
        ha_version: String,
    },
    AuthInvalid {
        message: String,
    },
    Event(WSEvent),
    Result(WSResult),
    #[serde(untagged)]
    Unknown(Value),
}

/// The payload sent to Home Assistant to authenticate
#[derive(Debug, Serialize)]
pub struct AuthPayload {
    #[serde(rename = "type")]
    pub msg_type: String,
    pub access_token: String,
}

impl AuthPayload {
    pub fn new(token: String) -> Self {
        Self {
            msg_type: "auth".to_string(),
            access_token: token,
        }
    }
}

#[derive(Debug, Deserialize, PartialEq, Clone)]
pub struct WSEvent {
    pub id: u64,
    pub event: Value,
}

#[derive(Debug, Deserialize, PartialEq)]
pub struct WSResult {
    pub id: u64,
    pub success: bool,
    pub result: Option<Value>,
    pub error: Option<ErrorCode>,
}

impl WSResult {
    pub fn is_ok(&self) -> bool {
        self.success
    }

    pub fn is_err(&self) -> bool {
        !self.success
    }

    pub fn result(self) -> HaResult<Value> {
        if self.success {
            return Ok(self.result.unwrap_or(Value::Null));
        }
        Err(HaEngineError::ResponseError(self))
    }
}

#[derive(Debug, Deserialize, PartialEq)]
pub struct ErrorCode {
    pub code: String,
    pub message: String,
}
