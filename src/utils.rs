use serde::Serialize;
use serde_json::Value;

pub(crate) fn append_id_to_payload<T: Serialize>(payload: &T, id: u64) -> Result<String, String> {
    let mut json_value =
        serde_json::to_value(payload).map_err(|e| format!("Failed to serialize payload: {}", e))?;

    if let Value::Object(ref mut map) = json_value {
        map.insert("id".to_string(), Value::Number(id.into()));
        serde_json::to_string(&json_value)
            .map_err(|e| format!("Failed to stringify payload: {}", e))
    } else {
        Err("Command must serialize to a JSON object".into())
    }
}
