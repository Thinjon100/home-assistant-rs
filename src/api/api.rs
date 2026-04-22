use async_trait::async_trait;
use serde::de::DeserializeOwned;
use serde_json::Value;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use tokio::sync::broadcast;
use tracing::instrument;

use crate::api::error::HaApiResult;
use crate::api::event_receiver::HaEventReceiver;
use crate::api::transport::{HaRestTransport, HaWsTransport};
use crate::api::types::{
    HaCommand, HaServiceResponse, HassConfig, HassEntity, HassPanels, HassServices,
};
use crate::config::HaConfig;
use crate::transport::HaEngineError;
use crate::transport::client::{HaRestClient, HaWsClient};
use crate::utils::append_id_to_payload;

/// A subscription handle for Home Assistant events.
pub struct HaEventSubscription {
    /// The unique subscription ID.
    pub id: u64,
    /// The stream receiver for events.
    pub receiver: HaEventReceiver,
}

/// The high-level API for interacting with Home Assistant.
///
/// This struct combines WebSocket and REST capabilities and provides
/// a strongly-typed interface for common operations like fetching states
/// and calling services.
pub struct HaApi {
    ws_client: Arc<dyn HaWsTransport>,
    rest_client: Arc<dyn HaRestTransport>,
    dry_run: Arc<AtomicBool>,
    telemetry: Option<crate::telemetry::TelemetryHandle>,
}

impl HaApi {
    /// Creates a new HaApi instance.
    ///
    /// # Arguments
    ///
    /// * `ws_client` - The WebSocket transport to use for communication.
    /// * `rest_client` - The REST transport to use for communication.
    /// * `dry_run` - Whether to use dry run mode.
    /// * `telemetry` - Optional telemetry handle.
    pub fn new(
        ws_client: Arc<dyn HaWsTransport>,
        rest_client: Arc<dyn HaRestTransport>,
        dry_run: Arc<AtomicBool>,
        telemetry: Option<crate::telemetry::TelemetryHandle>,
    ) -> Self {
        Self {
            ws_client,
            rest_client,
            dry_run,
            telemetry,
        }
    }

    /// Connects to Home Assistant and returns a high-level API instance.
    ///
    /// This is the primary way to initialize the library.
    pub async fn connect(config: &HaConfig) -> HaApiResult<Self> {
        let ws_client = HaWsClient::connect(config).await?;
        let rest_client = HaRestClient::new(config);

        let dry_run_flag = config.dry_run.clone();

        Ok(Self::new(
            Arc::new(ws_client),
            Arc::new(rest_client),
            dry_run_flag,
            config.telemetry.clone(),
        ))
    }

    pub(crate) async fn execute_ws_command<T>(&self, command: &HaCommand) -> HaApiResult<T>
    where
        T: DeserializeOwned,
    {
        let (_id, raw_result) = self.ws_client.send_command(command).await?;

        Self::deserialize_value(raw_result)
    }

    pub(crate) fn deserialize_value<T>(value: Value) -> HaApiResult<T>
    where
        T: DeserializeOwned,
    {
        let parsed: T = serde_json::from_value(value)?;
        Ok(parsed)
    }
}

/// Core trait providing access to Home Assistant API operations.
#[async_trait]
pub trait HaApiProvider: Send + Sync {
    /// Fires an event to the Home Assistant event bus.
    async fn fire_event(&self, event_type: &str, event_data: Option<Value>) -> HaApiResult<()>;
    /// Fetches the current state of all entities.
    async fn get_states(&self) -> HaApiResult<Vec<HassEntity>>;
    /// Fetches the Home Assistant server configuration.
    async fn get_config(&self) -> HaApiResult<HassConfig>;
    /// Fetches the list of available services.
    async fn get_services(&self) -> HaApiResult<HassServices>;
    /// Fetches the list of available panels.
    async fn get_panels(&self) -> HaApiResult<HassPanels>;
    /// Subscribes to events of a specific type.
    async fn subscribe_events(&self, event_type: &str) -> HaApiResult<HaEventSubscription>;
    /// Unsubscribes from events using a previously obtained subscription token.
    async fn unsubscribe_events(&self, sub_token: &HaEventSubscription) -> HaApiResult<()>;
    /// Calls a Home Assistant service.
    async fn call_service(
        &self,
        domain: &str,
        service: &str,
        service_data: Option<Value>,
        target: Option<Value>,
    ) -> HaApiResult<()>;
    /// Calls a service and returns the raw JSON response.
    async fn call_service_with_response_raw(
        &self,
        domain: &str,
        service: &str,
        service_data: Option<Value>,
        target: Option<Value>,
    ) -> HaApiResult<Value>;
    /// Fetches the state of a single entity.
    async fn get_state(&self, entity_id: &str) -> HaApiResult<HassEntity>;
}

/// Trait for generic HaApiProvider implementations.
#[async_trait]
pub trait HaApiProviderGenerics: HaApiProvider {
    /// Helper for calling a service that returns a response, with automatic deserialization.
    async fn call_service_with_response<T>(
        &self,
        domain: &str,
        service: &str,
        service_data: Option<Value>,
        target: Option<Value>,
    ) -> HaApiResult<T>
    where
        T: DeserializeOwned + Send,
    {
        let val = self
            .call_service_with_response_raw(domain, service, service_data, target)
            .await?;

        let wrapper: HaServiceResponse<T> = serde_json::from_value(val)?;

        Ok(wrapper.response)
    }
}

// Blanket implementation for any provider (dyn or concrete)
impl<T: HaApiProvider + ?Sized> HaApiProviderGenerics for T {}

#[async_trait]
impl HaApiProvider for HaApi {
    async fn fire_event(&self, event_type: &str, event_data: Option<Value>) -> HaApiResult<()> {
        self.execute_ws_command(&HaCommand::FireEvent {
            event_type: event_type.to_string(),
            event_data,
        })
        .await
    }

    async fn get_states(&self) -> HaApiResult<Vec<HassEntity>> {
        let start = std::time::Instant::now();
        let result = self
            .execute_ws_command::<Vec<HassEntity>>(&HaCommand::GetStates)
            .await;
        let duration = start.elapsed();

        if let Some(telemetry) = &self.telemetry {
            let count = match &result {
                Ok(states) => states.len() as i64,
                Err(_) => -1,
            };

            telemetry.record_api_call("get_states", duration.as_millis() as u64, count);
        }

        result
    }

    async fn get_config(&self) -> HaApiResult<HassConfig> {
        self.execute_ws_command(&HaCommand::GetConfig).await
    }

    async fn get_services(&self) -> HaApiResult<HassServices> {
        self.execute_ws_command(&HaCommand::GetServices).await
    }

    async fn get_panels(&self) -> HaApiResult<HassPanels> {
        self.execute_ws_command(&HaCommand::GetPanels).await
    }

    async fn subscribe_events(&self, event_type: &str) -> HaApiResult<HaEventSubscription> {
        let cmd = HaCommand::SubscribeEvents {
            event_type: event_type.to_string(),
        };

        let (id, _raw_result) = self.ws_client.send_command(&cmd).await?;

        let raw_json = append_id_to_payload(&cmd, id).map_err(|e| {
            HaEngineError::ProtocolError(format!("Failed to serialize payload: {}", e))
        })?;

        let (sender, receiver) = broadcast::channel(100);
        self.ws_client
            .attach_subscription(id, raw_json, sender)
            .await?;

        let typed_receiver = HaEventReceiver::new(receiver);

        Ok(HaEventSubscription {
            id,
            receiver: typed_receiver,
        })
    }

    async fn unsubscribe_events(&self, sub_token: &HaEventSubscription) -> HaApiResult<()> {
        let cmd = HaCommand::UnsubscribeEvents {
            subscription: sub_token.id,
        };
        self.ws_client.send_command(&cmd).await?;

        self.ws_client.detach_subscription(sub_token.id).await?;

        Ok(())
    }

    #[instrument(skip(self, service_data, target), err)]
    async fn call_service(
        &self,
        domain: &str,
        service: &str,
        service_data: Option<Value>,
        target: Option<Value>,
    ) -> HaApiResult<()> {
        if self.dry_run.load(Ordering::Relaxed) {
            tracing::warn!(
                "🦺 [DRY RUN] Suppressed service call | Target: {:?} | Data: {:?}",
                target,
                service_data
            );
            return Ok(());
        }

        // Standard execution log
        tracing::info!("🚀 [EXECUTING] Firing service call");

        let command = HaCommand::CallService {
            domain: domain.to_string(),
            service: service.to_string(),
            service_data,
            target,
            return_response: None,
        };

        let _ = self.execute_ws_command::<serde_json::Value>(&command).await;
        Ok(())
    }

    #[instrument(skip(self, service_data, target), err)]
    async fn call_service_with_response_raw(
        &self,
        domain: &str,
        service: &str,
        service_data: Option<Value>,
        target: Option<Value>,
    ) -> HaApiResult<Value> {
        let command = HaCommand::CallService {
            domain: domain.to_string(),
            service: service.to_string(),
            service_data,
            target,
            return_response: Some(true),
        };

        tracing::info!("🚀 [EXECUTING] Firing service call");

        self.execute_ws_command(&command).await
    }

    async fn get_state(&self, entity_id: &str) -> HaApiResult<HassEntity> {
        let rest_path = format!("/states/{}", entity_id);
        let response = self.rest_client.get(&rest_path).await?;
        Ok(serde_json::from_str::<HassEntity>(&response)?)
    }
}
