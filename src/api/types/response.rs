use serde::Deserialize;
use serde_json::Value;

#[derive(Debug, Deserialize)]
pub struct HaServiceResponse<T> {
    pub context: Value,

    pub response: T,
}
