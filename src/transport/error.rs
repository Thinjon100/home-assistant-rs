use super::types::protocol::WSResult;
use thiserror::Error;

pub type HaResult<T> = std::result::Result<T, HaEngineError>;

/// Defines all possible errors that can occur within the ha-engine library.
#[derive(Debug, Error)]
pub enum HaEngineError {
    #[error("Configuration error: {0}")]
    ConfigError(#[from] crate::config::HaConfigError),

    #[error("Failed to connect to Home Assistant at {url}")]
    ConnectionFailed { url: String },

    #[error("Home Assistant authentication failed")]
    AuthenticationFailed,

    // This allows us to implicitly convert from a raw Tungstenite WebSocket error into our custom error later!
    #[error("WebSocket error occurred: {0}")]
    WebSocketError(String),

    // Wraps serde JSON parsing errors
    #[error("Failed to serialize/deserialize JSON: {0}")]
    JsonError(#[from] serde_json::Error),

    // For protocol violations (e.g., getting a Binary frame when we expected AuthRequired)
    #[error("Home Assistant protocol violation: {0}")]
    ProtocolError(String),

    #[error("ResponseError: {0:?}")]
    ResponseError(WSResult),

    #[error("REST API error: {0}")]
    RestError(#[from] reqwest::Error),
}
