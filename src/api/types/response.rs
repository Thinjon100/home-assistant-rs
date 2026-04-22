use serde::Deserialize;
use serde_json::Value;

/// Represents a generic response from the Home Assistant API.
///
/// This struct is used for API calls that return a response payload, such as service calls.
#[derive(Debug, Deserialize)]
pub struct HaServiceResponse<T> {
    /// The context associated with the API call.
    pub context: Value,

    /// The response data.
    pub response: T,
}
