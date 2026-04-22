use crate::transport::error::HaEngineError;
use thiserror::Error;

pub type HaApiResult<T> = std::result::Result<T, HaApiError>;

#[derive(Debug, Error)]
pub enum HaApiError {
    #[error("Transport layer failed: {0}")]
    Transport(#[from] HaEngineError),

    #[error("Failed to parse Home Assistant data: {0}")]
    Parse(#[from] serde_json::Error),

    #[error("Unknown service requested: {domain}.{service}")]
    UnknownService { domain: String, service: String },

    #[error("Home Assistant rejected the API call: {0}")]
    ApiRejection(String),
}
