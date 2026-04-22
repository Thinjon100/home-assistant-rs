use async_trait::async_trait;
use home_assistant_rs::api::api::{HaApi, HaApiProvider};
use home_assistant_rs::api::transport::{HaRestTransport, HaWsTransport};
use home_assistant_rs::api::types::HaCommand;
use home_assistant_rs::transport::HaResult;
use home_assistant_rs::transport::types::protocol::WSEvent;
use serde_json::{Value, json};
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use tokio::sync::broadcast;

// --- Mock Implementations ---

struct MockWsTransport {
    response: Value,
}

#[async_trait]
impl HaWsTransport for MockWsTransport {
    async fn send_command(&self, _command: &HaCommand) -> HaResult<(u64, Value)> {
        Ok((1, self.response.clone()))
    }
    async fn attach_subscription(
        &self,
        _id: u64,
        _raw_json: String,
        _sender: broadcast::Sender<WSEvent>,
    ) -> HaResult<()> {
        Ok(())
    }
    async fn detach_subscription(&self, _id: u64) -> HaResult<()> {
        Ok(())
    }
}

struct MockRestTransport {
    response: String,
}

#[async_trait]
impl HaRestTransport for MockRestTransport {
    async fn get(&self, _path: &str) -> HaResult<String> {
        Ok(self.response.clone())
    }
    async fn post(&self, _path: &str, _body: &str) -> HaResult<String> {
        Ok("{}".to_string())
    }
}

// --- Tests ---

#[tokio::test]
async fn test_api_get_states_mocked() {
    let mock_ws = Arc::new(MockWsTransport {
        response: json!([
            {
                "entity_id": "light.test",
                "state": "on",
                "last_changed": "2023-01-01T00:00:00Z",
                "last_updated": "2023-01-01T00:00:00Z",
                "attributes": {},
                "context": {"id": "test", "parent_id": null, "user_id": null}
            }
        ]),
    });
    let mock_rest = Arc::new(MockRestTransport {
        response: "".to_string(),
    });

    let api = HaApi::new(mock_ws, mock_rest, Arc::new(AtomicBool::new(false)), None);
    let states = api.get_states().await.unwrap();

    assert_eq!(states.len(), 1);
    assert_eq!(states[0].entity_id, "light.test");
    assert_eq!(states[0].state, "on");
}

#[tokio::test]
async fn test_api_get_state_mocked() {
    let mock_ws = Arc::new(MockWsTransport {
        response: json!({}),
    });
    let mock_rest = Arc::new(MockRestTransport {
        response: json!({
            "entity_id": "sensor.test",
            "state": "42",
            "last_changed": "2023-01-01T00:00:00Z",
            "last_updated": "2023-01-01T00:00:00Z",
            "attributes": {},
            "context": {"id": "test", "parent_id": null, "user_id": null}
        })
        .to_string(),
    });

    let api = HaApi::new(mock_ws, mock_rest, Arc::new(AtomicBool::new(false)), None);
    let state = api.get_state("sensor.test").await.unwrap();

    assert_eq!(state.entity_id, "sensor.test");
    assert_eq!(state.state, "42");
}
