use crate::api::error::HaApiError;
use thiserror::Error;

pub type HaStateResult<T> = std::result::Result<T, CacheLayerError>;

#[derive(Debug, Error)]
pub enum CacheLayerError {
    #[error("Failed to parse Home Assistant data: {0}")]
    Parse(#[from] serde_json::Error),

    #[error("Home Assistant API error: {0}")]
    ApiError(#[from] HaApiError),

    #[error("Entity not found in cache")]
    CacheMiss,

    #[error("Domain mismatch. Expected '{expected}', got '{actual}'")]
    WrongDomain { expected: String, actual: String },

    #[error("Failed to parse attributes: {0}")]
    ParseFailed(String),

    #[error("Invalid state value: {0}")]
    InvalidState(String),

    #[error("Type mismatch. Expected '{expected}' for key '{key}'")]
    TypeMismatch { key: String, expected: String },
}
