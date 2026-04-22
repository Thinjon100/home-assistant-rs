use crate::transport::error::HaEngineError;
use thiserror::Error;

/// Result type for Home Assistant API operations.
pub type HaApiResult<T> = std::result::Result<T, HaApiError>;

/// Errors that can occur when interacting with the Home Assistant API.
#[derive(Debug, Error)]
pub enum HaApiError {
    /// The underlying transport layer (WebSocket or REST) failed.
    #[error("Transport layer failed: {0}")]
    Transport(#[from] HaEngineError),

    /// Failed to parse JSON data from Home Assistant.
    #[error("Failed to parse Home Assistant data: {0}")]
    Parse(#[from] serde_json::Error),

    /// The requested service does not exist in Home Assistant.
    #[error("Unknown service requested: {domain}.{service}")]
    UnknownService {
        /// The domain of the service (e.g., "light").
        domain: String,
        /// The name of the service (e.g., "turn_on").
        service: String,
    },

    /// Home Assistant received the request but rejected it (e.g., permission denied).
    #[error("Home Assistant rejected the API call: {0}")]
    ApiRejection(String),
    /// The API call was blocked by a local ServiceGuard.
    #[error("API call blocked by guard: {0}")]
    ServiceBlocked(String),
}
