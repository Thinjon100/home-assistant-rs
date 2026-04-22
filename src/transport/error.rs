use super::types::protocol::WSResult;
use thiserror::Error;

/// Type alias for a `Result` using `HaEngineError`.
///
/// This is used throughout the library as a convenient shorthand for `std::result::Result<T, HaEngineError>`.
///
/// # Type Parameters
///
/// * `T` - The type of the success value.
///
/// # Examples
///
/// ```rust
/// use home_assistant_rs::transport::error::{HaEngineError, HaResult};
///
/// fn try_something() -> HaResult<i32> {
///     Ok(42)
/// }
/// ```
pub type HaResult<T> = std::result::Result<T, HaEngineError>;

/// Defines all possible errors that can occur within the ha-engine library.
#[derive(Debug, Error)]
pub enum HaEngineError {
    /// Configuration error.
    #[error("Configuration error: {0}")]
    ConfigError(#[from] crate::config::HaConfigError),

    /// Failed to connect to Home Assistant.
    #[error("Failed to connect to Home Assistant at {url}")]
    ConnectionFailed {
        /// URL that failed to connect to.
        url: String,
    },

    /// Home Assistant authentication failed.
    #[error("Home Assistant authentication failed")]
    AuthenticationFailed,

    /// WebSocket error occurred.
    #[error("WebSocket error occurred: {0}")]
    WebSocketError(String),

    /// Failed to serialize or deserialize JSON.
    #[error("Failed to serialize/deserialize JSON: {0}")]
    JsonError(#[from] serde_json::Error),

    /// Home Assistant protocol violation.
    #[error("Home Assistant protocol violation: {0}")]
    ProtocolError(String),

    /// Home Assistant protocol violation response error.
    #[error("ResponseError: {0:?}")]
    ResponseError(WSResult),

    /// REST API error.
    #[error("REST API error: {0}")]
    RestError(#[from] reqwest::Error),
}
