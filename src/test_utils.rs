use async_trait::async_trait;
use chrono::{TimeZone, Utc};
use serde_json::{Value, json};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use tokio::sync::broadcast;

use crate::api::api::{HaApiProvider, HaEventSubscription};
use crate::api::error::HaApiResult;
use crate::api::event_receiver::HaEventReceiver;
use crate::api::types::entity::Context;
use crate::api::types::{HassConfig, HassEntity, HassPanels, HassServices};
use crate::state::domains::domain::TryFromAttributes;
use crate::transport::types::protocol::WSEvent;

/// A mock implementation of `HaApiProvider` for use in unit tests.
///
/// This allows testing automation logic without a live Home Assistant connection.
pub struct MockHaApi {
    /// The list of entities to return when `get_states` is called.
    pub states: Vec<HassEntity>,
    /// A counter for how many times `get_state` has been called.
    pub get_state_call_count: Arc<AtomicUsize>,
    /// The sender for broadcasting mock events.
    pub event_sender: broadcast::Sender<WSEvent>,
}

impl MockHaApi {
    /// Creates a new `MockHaApi` with no initial states.
    pub fn new() -> (Self, broadcast::Sender<WSEvent>) {
        let (tx, _) = broadcast::channel(10);
        (
            Self {
                states: Vec::new(),
                get_state_call_count: Arc::new(AtomicUsize::new(0)),
                event_sender: tx.clone(),
            },
            tx,
        )
    }

    /// Creates a new `MockHaApi` pre-populated with the given states.
    pub fn with_states(states: Vec<HassEntity>) -> (Self, broadcast::Sender<WSEvent>) {
        let (tx, _) = broadcast::channel(10);
        (
            Self {
                states,
                get_state_call_count: Arc::new(AtomicUsize::new(0)),
                event_sender: tx.clone(),
            },
            tx,
        )
    }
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

        // Find the entity in the mock states, otherwise return a default
        if let Some(entity) = self.states.iter().find(|e| e.entity_id == entity_id) {
            return Ok(entity.clone());
        }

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

/// A harness for testing new domain implementations.
///
/// This provides a declarative way to verify state parsing, attribute parsing,
/// and full entity conversion for any type that implements [`TryFromAttributes`].
pub struct DomainTestHarness<T: TryFromAttributes> {
    _phantom: std::marker::PhantomData<T>,
}

impl<T> DomainTestHarness<T>
where
    T: TryFromAttributes + std::fmt::Debug + PartialEq,
    T::State: std::fmt::Debug + PartialEq,
{
    /// Creates a new `DomainTestHarness` for the given type.
    pub fn new() -> Self {
        Self {
            _phantom: std::marker::PhantomData,
        }
    }

    /// Verifies that a raw string state maps to the expected strongly-typed state.
    ///
    /// # Panics
    /// Panics if the parse fails or the result doesn't match the expectation.
    pub fn test_state(&self, input: &str, expected: T::State) -> &Self {
        let actual = T::try_from_state(input).unwrap_or_else(|e| {
            panic!(
                "Failed to parse state '{}' for domain {}: {}",
                input,
                T::EXPECTED_DOMAIN,
                e
            )
        });
        assert_eq!(
            actual, expected,
            "State mismatch for input '{}' in domain {}",
            input,
            T::EXPECTED_DOMAIN
        );
        self
    }

    /// Verifies that a JSON blob maps to the expected strongly-typed attributes.
    ///
    /// # Panics
    /// Panics if the parse fails or the result doesn't match the expectation.
    pub fn test_attributes(&self, input: Value, expected: T) -> &Self {
        let actual = T::try_from_value(&input).unwrap_or_else(|e| {
            panic!(
                "Failed to parse attributes for domain {}: {}",
                T::EXPECTED_DOMAIN,
                e
            )
        });
        assert_eq!(
            actual, expected,
            "Attribute mismatch for domain {}",
            T::EXPECTED_DOMAIN
        );
        self
    }

    /// Verifies that a full [`HassEntity`] can be converted into a [`crate::state::domains::domain::DomainEntity<T>`].
    ///
    /// # Panics
    /// Panics if the conversion fails.
    pub fn test_full_entity(&self, entity_id: &str, state: &str, attributes: Value) -> &Self {
        let hass_entity = HassEntity {
            entity_id: entity_id.to_string(),
            state: state.to_string(),
            last_changed: Utc::now(),
            last_updated: Utc::now(),
            attributes,
            context: None,
        };

        let result = crate::state::domains::domain::DomainEntity::<T>::from_hass_entity(hass_entity);
        assert!(
            result.is_ok(),
            "Failed to create DomainEntity for {}: {:?}",
            entity_id,
            result.err()
        );
        self
    }

    /// Verifies that the harness correctly rejects an entity with an incorrect domain.
    ///
    /// # Panics
    /// Panics if the conversion succeeds (it should fail).
    pub fn test_wrong_domain(&self, entity_id: &str) -> &Self {
        let hass_entity = HassEntity {
            entity_id: entity_id.to_string(),
            state: "irrelevant".to_string(),
            last_changed: Utc::now(),
            last_updated: Utc::now(),
            attributes: json!({}),
            context: None,
        };

        let result = crate::state::domains::domain::DomainEntity::<T>::from_hass_entity(hass_entity);
        assert!(
            result.is_err(),
            "Harness failed to reject incorrect domain '{}' for type {}",
            entity_id,
            T::EXPECTED_DOMAIN
        );
        self
    }
}
