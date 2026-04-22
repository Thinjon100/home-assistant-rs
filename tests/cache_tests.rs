use async_trait::async_trait;
use chrono::{TimeZone, Utc};
use home_assistant_rs::api::api::{HaApiProvider, HaEventSubscription};
use home_assistant_rs::api::error::HaApiResult;
use home_assistant_rs::api::event_receiver::HaEventReceiver;
use home_assistant_rs::api::types::entity::Context;
use home_assistant_rs::api::types::{HassConfig, HassEntity, HassPanels, HassServices};
use home_assistant_rs::state::domains::domain::TryFromAttributes;
use home_assistant_rs::state::smart_home_cache::SmartHomeCache;
use home_assistant_rs::transport::types::protocol::WSEvent;
use serde_json::{Value, json};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use tokio::sync::broadcast;

// --- Specialized Mock for Cache Testing ---

struct MockHaApi {
    states: Vec<HassEntity>,
    get_state_call_count: Arc<AtomicUsize>,
    event_sender: broadcast::Sender<WSEvent>,
}

#[async_trait]
impl HaApiProvider for MockHaApi {
    async fn fire_event(&self, _event_type: &str, _event_data: Option<Value>) -> HaApiResult<()> {
        Ok(())
    }

    async fn get_states(&self) -> HaApiResult<Vec<HassEntity>> {
        Ok(self.states.clone())
    }

    async fn get_config(&self) -> HaApiResult<HassConfig> {
        unimplemented!()
    }

    async fn get_services(&self) -> HaApiResult<HassServices> {
        unimplemented!()
    }

    async fn get_panels(&self) -> HaApiResult<HassPanels> {
        unimplemented!()
    }

    async fn subscribe_events(&self, _event_type: &str) -> HaApiResult<HaEventSubscription> {
        let receiver = self.event_sender.subscribe();
        Ok(HaEventSubscription {
            id: 1,
            receiver: HaEventReceiver::new(receiver),
        })
    }

    async fn unsubscribe_events(&self, _sub_token: &HaEventSubscription) -> HaApiResult<()> {
        Ok(())
    }

    async fn call_service(
        &self,
        _domain: &str,
        _service: &str,
        _service_data: Option<Value>,
        _target: Option<Value>,
    ) -> HaApiResult<()> {
        Ok(())
    }

    async fn call_service_with_response_raw(
        &self,
        _domain: &str,
        _service: &str,
        _service_data: Option<Value>,
        _target: Option<Value>,
    ) -> HaApiResult<Value> {
        Ok(json!({}))
    }

    async fn get_state(&self, entity_id: &str) -> HaApiResult<HassEntity> {
        self.get_state_call_count.fetch_add(1, Ordering::SeqCst);
        Ok(HassEntity {
            entity_id: entity_id.to_string(),
            state: "fetched".to_string(),
            last_changed: Utc.with_ymd_and_hms(2023, 1, 1, 0, 0, 0).unwrap(),
            last_updated: Utc.with_ymd_and_hms(2023, 1, 1, 0, 0, 0).unwrap(),
            attributes: json!({}),
            context: Some(Context {
                id: "test".to_string(),
                parent_id: None,
                user_id: None,
            }),
        })
    }
}

// --- Tests ---

#[tokio::test]
async fn test_cache_initial_population() {
    let mock_states = vec![
        HassEntity {
            entity_id: "light.living_room".to_string(),
            state: "on".to_string(),
            last_changed: Utc.with_ymd_and_hms(2023, 1, 1, 0, 0, 0).unwrap(),
            last_updated: Utc.with_ymd_and_hms(2023, 1, 1, 0, 0, 0).unwrap(),
            attributes: json!({}),
            context: Some(Context {
                id: "1".to_string(),
                parent_id: None,
                user_id: None,
            }),
        },
        HassEntity {
            entity_id: "light.kitchen".to_string(),
            state: "off".to_string(),
            last_changed: Utc.with_ymd_and_hms(2023, 1, 1, 0, 0, 0).unwrap(),
            last_updated: Utc.with_ymd_and_hms(2023, 1, 1, 0, 0, 0).unwrap(),
            attributes: json!({}),
            context: Some(Context {
                id: "2".to_string(),
                parent_id: None,
                user_id: None,
            }),
        },
    ];

    let (tx, _) = broadcast::channel(10);
    let mock_api = Arc::new(MockHaApi {
        states: mock_states.clone(),
        get_state_call_count: Arc::new(AtomicUsize::new(0)),
        event_sender: tx,
    });

    let cache = SmartHomeCache::new(mock_api);

    // Manually trigger the population logic (which is usually in initialize)
    let initial_states = cache.api().get_states().await.unwrap();
    for state in initial_states {
        cache
            .get_container(&state.entity_id)
            .apply_update(state)
            .await;
    }

    // Verify
    let light = cache
        .get::<TestAttributes>("light.living_room")
        .await
        .unwrap();
    assert_eq!(light.state, "on");

    let kitchen = cache.get::<TestAttributes>("light.kitchen").await.unwrap();
    assert_eq!(kitchen.state, "off");
}

#[tokio::test]
async fn test_cache_get_auto_fetch() {
    let (tx, _) = broadcast::channel(10);
    let call_count = Arc::new(AtomicUsize::new(0));
    let mock_api = Arc::new(MockHaApi {
        states: vec![],
        get_state_call_count: call_count.clone(),
        event_sender: tx,
    });

    let cache = SmartHomeCache::new(mock_api);

    // Requesting an unknown entity should trigger get_state
    let entity = cache.get::<TestAttributes>("light.new_one").await.unwrap();

    assert_eq!(entity.state, "fetched");
    assert_eq!(call_count.load(Ordering::SeqCst), 1);

    // Requesting it again should NOT trigger get_state (cached)
    let _ = cache.get::<TestAttributes>("light.new_one").await.unwrap();
    assert_eq!(call_count.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn test_cache_ws_update() {
    let (tx, _) = broadcast::channel(10);
    let mock_api = Arc::new(MockHaApi {
        states: vec![],
        get_state_call_count: Arc::new(AtomicUsize::new(0)),
        event_sender: tx.clone(),
    });

    let cache = SmartHomeCache::new(mock_api);
    let _handles = cache.start_sync_loops().await.unwrap();

    // Give the loop a moment to start
    tokio::task::yield_now().await;

    // Send a WS event
    // The raw WSEvent.event must be a serialized HassEvent
    let hass_event_json = json!({
        "event_type": "state_changed",
        "data": {
            "entity_id": "light.test",
            "new_state": {
                "entity_id": "light.test",
                "state": "dimmed",
                "last_changed": "2023-01-01T00:00:01Z",
                "last_updated": "2023-01-01T00:00:01Z",
                "attributes": {},
                "context": {"id": "ws-update"}
            },
            "old_state": null
        },
        "origin": "LOCAL",
        "time_fired": "2023-01-01T00:00:01Z",
        "context": {"id": "ws-update"}
    });

    let ws_event = WSEvent {
        id: 1,
        event: hass_event_json,
    };

    tx.send(ws_event).unwrap();

    // Wait for the async task to process it
    let mut success = false;
    for _ in 0..20 {
        tokio::time::sleep(tokio::time::Duration::from_millis(50)).await;
        if let Ok(e) = cache.get::<TestAttributes>("light.test").await {
            if e.state == "dimmed" {
                success = true;
                break;
            }
        }
    }

    assert!(success, "Cache did not update from WS event");
}

#[derive(Debug, serde::Deserialize, Clone)]
struct TestAttributes {}

impl TryFromAttributes for TestAttributes {
    const EXPECTED_DOMAIN: &'static str = "light";
    type State = String;

    fn try_from_state(state: &str) -> home_assistant_rs::state::error::HaStateResult<Self::State> {
        Ok(state.to_string())
    }

    fn try_from_value(_attributes: &Value) -> home_assistant_rs::state::error::HaStateResult<Self> {
        Ok(TestAttributes {})
    }
}
