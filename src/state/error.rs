use crate::api::error::HaApiError;
use thiserror::Error;

/// Result type for operations that can fail with a `CacheLayerError`.
pub type HaStateResult<T> = std::result::Result<T, CacheLayerError>;

/// Error type for operations that can fail with a `CacheLayerError`.
#[derive(Debug, Error)]
pub enum CacheLayerError {
    /// Failed to parse Home Assistant data.
    #[error("Failed to parse Home Assistant data: {0}")]
    Parse(#[from] serde_json::Error),

    /// Home Assistant API error.
    #[error("Home Assistant API error: {0}")]
    ApiError(#[from] HaApiError),

    /// Entity not found in cache.
    #[error("Entity not found in cache")]
    CacheMiss,

    /// Domain mismatch. Expected '{expected}', got '{actual}'.
    #[error("Domain mismatch. Expected '{expected}', got '{actual}'")]
    WrongDomain {
        /// The expected domain.
        expected: String,
        /// The actual domain.
        actual: String,
    },

    /// Failed to parse attributes.
    #[error("Failed to parse attributes: {0}")]
    ParseFailed(String),

    /// Invalid state value.
    #[error("Invalid state value: {0}")]
    InvalidState(String),

    /// Type mismatch. Expected '{expected}' for key '{key}'.
    #[error("Type mismatch. Expected '{expected}' for key '{key}'")]
    TypeMismatch {
        /// The key that caused the type mismatch.
        key: String,
        /// The expected type.
        expected: String,
    },

    /// Service call was blocked by a ServiceGuard.
    #[error("Service call blocked: {0}")]
    ServiceBlocked(String),
}
