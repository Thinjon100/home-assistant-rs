use super::engine::HaEngine;
use super::error::{HaEngineError, HaResult};
use super::types::engine::{
    HaConnectionState, TrackedCommand, TrackedSubscription, TransportControl,
};
use super::types::protocol::WSEvent;
use crate::api::transport::{HaRestTransport, HaWsTransport};
use crate::api::types::HaCommand;
use crate::config::HaConfig;
use crate::utils::append_id_to_payload;
use async_trait::async_trait;
use reqwest::{Client, header};
use serde::Serialize;
use serde_json::Value;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use tokio::sync::{broadcast, mpsc, oneshot, watch};
use tracing::info;

/// A lower-level WebSocket client for Home Assistant.
///
/// This client manages the background engine, authentication, and message ID tracking.
/// It is typically used via the higher-level `HaApi` wrapper.
#[derive(Clone)]
pub struct HaWsClient {
    command_tx: mpsc::Sender<TransportControl>,
    state_rx: watch::Receiver<HaConnectionState>,
    next_id: Arc<AtomicU64>,
}

impl HaWsClient {
    /// Connects to the Home Assistant WebSocket API and starts the background engine.
    ///
    /// This method will block until the initial authentication handshake is complete.
    pub async fn connect(config: &HaConfig) -> HaResult<Self> {
        info!("Initializing Home Assistant WebSocket Client...");

        // mpsc: For sending commands TO the engine
        let (command_tx, command_rx) = mpsc::channel(100);

        // watch: For monitoring connection state
        let (state_tx, state_rx) = watch::channel(HaConnectionState::Disconnected);

        // Instantiate the hidden engine actor
        let engine = HaEngine::new(
            config.websocket_url(),
            config.token.clone(),
            command_rx,
            state_tx,
        );

        tokio::spawn(async move {
            engine.run().await;
        });

        // 4. Await the initial connection
        // We clone state_rx so we can watch for the "Connected" state before returning.
        let mut watcher = state_rx.clone();

        // Loop until we see Connected or the engine dies
        while *watcher.borrow() != HaConnectionState::Connected {
            watcher.changed().await.map_err(|_| {
                HaEngineError::ProtocolError("Engine died during initial connection".into())
            })?;
        }

        info!("Client is now logically connected.");

        Ok(Self {
            command_tx,
            state_rx,
            next_id: Arc::new(AtomicU64::new(1)),
        })
    }

    /// Provides a way to monitor connection drops/reconnects.
    pub fn get_state_receiver(&self) -> watch::Receiver<HaConnectionState> {
        self.state_rx.clone()
    }

    /// Internal helper to get a unique ID
    fn next_command_id(&self) -> u64 {
        self.next_id.fetch_add(1, Ordering::SeqCst)
    }

    /// Sends a serializable command to Home Assistant and awaits the response.
    ///
    /// Returns the unique command ID and the raw JSON response.
    pub async fn send_command<T: Serialize>(&self, command: T) -> HaResult<(u64, Value)> {
        if *self.state_rx.borrow() != HaConnectionState::Connected {
            return Err(HaEngineError::ConnectionFailed { url: "N/A".into() });
        }

        let command_id = self.next_command_id();

        let raw_json = append_id_to_payload(&command, command_id).map_err(|e| {
            HaEngineError::ProtocolError(format!("Failed to serialize payload: {}", e))
        })?;

        let (response_tx, response_rx) = oneshot::channel();

        let cmd = TrackedCommand {
            id: command_id,
            raw_json,
            response_channel: response_tx,
        };

        self.command_tx
            .send(TransportControl::Command(cmd))
            .await
            .map_err(|_| {
                HaEngineError::ProtocolError("Engine actor died. Cannot send command.".into())
            })?;

        let ha_verdict = response_rx.await.map_err(|_| {
            HaEngineError::ProtocolError("Engine dropped the response channel.".into())
        })??;

        Ok((command_id, ha_verdict))
    }

    /// Notifies the engine to start routing events for a specific ID to the provided channel.
    /// Note: This does NOT send any JSON to HA; it just wires up the internal routing.
    pub async fn attach_subscription(
        &self,
        id: u64,
        raw_json: String,
        sender: broadcast::Sender<WSEvent>,
    ) -> HaResult<()> {
        let sub = TrackedSubscription {
            id,
            raw_json,
            event_sender: sender,
        };

        self.command_tx
            .send(TransportControl::Subscribe(sub))
            .await
            .map_err(|_| {
                HaEngineError::ProtocolError(
                    "Engine actor died. Cannot attach subscription.".into(),
                )
            })?;

        Ok(())
    }

    /// Notifies the engine to stop routing events for a specific ID and clean up tracking.
    pub async fn detach_subscription(&self, id: u64) -> HaResult<()> {
        self.command_tx
            .send(TransportControl::Unsubscribe(id))
            .await
            .map_err(|_| {
                HaEngineError::ProtocolError(
                    "Engine actor died. Cannot detach subscription.".into(),
                )
            })?;

        Ok(())
    }
}

#[async_trait]
impl HaWsTransport for HaWsClient {
    async fn send_command(&self, command: &HaCommand) -> HaResult<(u64, Value)> {
        self.send_command(command).await
    }

    async fn attach_subscription(
        &self,
        id: u64,
        raw_json: String,
        sender: broadcast::Sender<WSEvent>,
    ) -> HaResult<()> {
        self.attach_subscription(id, raw_json, sender).await
    }

    async fn detach_subscription(&self, id: u64) -> HaResult<()> {
        self.detach_subscription(id).await
    }
}

/// A client for interacting with the Home Assistant REST API.
#[derive(Clone)]
pub struct HaRestClient {
    client: Client,
    config: HaConfig,
}

impl HaRestClient {
    /// Creates a new REST client using the provided configuration.
    pub fn new(config: &HaConfig) -> Self {
        let mut headers = header::HeaderMap::new();
        let mut auth_value = header::HeaderValue::from_str(&format!("Bearer {}", config.token))
            .expect("Invalid token format");
        auth_value.set_sensitive(true);
        headers.insert(header::AUTHORIZATION, auth_value);
        headers.insert(
            header::CONTENT_TYPE,
            header::HeaderValue::from_static("application/json"),
        );

        let client = Client::builder()
            .default_headers(headers)
            .build()
            .expect("Failed to build HTTP client");

        Self {
            client,
            config: config.clone(),
        }
    }

    /// Performs a GET request to the Home Assistant API.
    pub async fn get(&self, path: &str) -> HaResult<String> {
        let url = format!(
            "{}{}",
            self.config.rest_api_url(),
            path.trim_start_matches('/')
        );

        let response = self.client.get(&url).send().await?.error_for_status()?;

        Ok(response.text().await?)
    }

    /// Performs a POST request to the Home Assistant API.
    pub async fn post(&self, path: &str, body: &str) -> HaResult<String> {
        let url = format!(
            "{}{}",
            self.config.rest_api_url(),
            path.trim_start_matches('/')
        );

        let response = self
            .client
            .post(&url)
            .body(body.to_string())
            .send()
            .await?
            .error_for_status()?;

        Ok(response.text().await?)
    }
}

#[async_trait]
impl HaRestTransport for HaRestClient {
    async fn get(&self, path: &str) -> HaResult<String> {
        self.get(path).await
    }

    async fn post(&self, path: &str, body: &str) -> HaResult<String> {
        self.post(path, body).await
    }
}
