use futures_util::{SinkExt, StreamExt};
use std::collections::HashMap;
use tokio::sync::{mpsc, watch};
use tokio_tungstenite::tungstenite::Message;
use tracing::{debug, error, info, trace, warn};

use crate::transport::error::{HaEngineError, HaResult};
use crate::transport::types::engine::{
    HaConnectionState, TrackedCommand, TrackedSubscription, TransportControl,
};
use crate::transport::types::protocol::HaMessage;

mod handshake;
use handshake::{HaWebSocketStream, Handshake};

/// Completely hidden from the public API
pub(crate) struct HaEngine {
    url: String,
    token: String,

    // The receiving end of the MPSC channel
    command_rx: mpsc::Receiver<TransportControl>,

    // The transmitting end of the state channel
    state_tx: watch::Sender<HaConnectionState>,

    // Transient commands waiting for a result
    pending_commands: HashMap<u64, TrackedCommand>,

    // Persistent event streams
    active_subscriptions: HashMap<u64, TrackedSubscription>,
}

impl HaEngine {
    pub(crate) fn new(
        url: String,
        token: String,
        command_rx: mpsc::Receiver<TransportControl>,
        state_tx: watch::Sender<HaConnectionState>,
    ) -> Self {
        Self {
            url,
            token,
            command_rx,
            state_tx,
            pending_commands: HashMap::new(),
            active_subscriptions: HashMap::new(),
        }
    }

    /// The outer loop that handles TCP disconnects, re-authentication, and DashMap flushing
    pub(crate) async fn run(mut self) {
        info!("Starting Home Assistant Background Engine...");
        loop {
            let _ = self.state_tx.send(HaConnectionState::Connecting);
            debug!("Attempting to establish TCP/TLS connection to HA...");

            match Handshake::connect_and_auth(&self.url, &self.token).await {
                Ok(mut socket) => {
                    let _ = self.state_tx.send(HaConnectionState::Connected);
                    info!("Successfully authenticated with Home Assistant!");

                    self.replay_active_state(&mut socket).await;

                    if let Err(e) = self.run_multiplex_loop(socket).await {
                        error!(error = %e, "Home Assistant connection lost");
                    }
                }
                Err(e) => {
                    error!(error = %e, "Failed to connect or authenticate");
                }
            }

            let _ = self.state_tx.send(HaConnectionState::Disconnected);

            warn!("Waiting 5 seconds before attempting to reconnect...");
            tokio::time::sleep(std::time::Duration::from_secs(5)).await;
        }
    }

    async fn run_multiplex_loop(&mut self, socket: HaWebSocketStream) -> HaResult<()> {
        info!("Entering multiplex loop. Engine is live.");

        let (mut sink, mut stream) = socket.split();

        loop {
            tokio::select! {
                Some(control) = self.command_rx.recv() => {
                    match control {
                        TransportControl::Command(cmd) => {
                            trace!("Dispatching command {}: {}", cmd.id, cmd.raw_json);
                            let json = cmd.raw_json.clone();
                            self.pending_commands.insert(cmd.id, cmd);
                            if let Err(e) = sink.send(Message::Text(json.into())).await {
                                return Err(HaEngineError::WebSocketError(e.to_string()));
                            }
                        }
                        TransportControl::Subscribe(sub) => {
                            trace!("Registering subscription {}: {}", sub.id, sub.raw_json);
                            self.active_subscriptions.insert(sub.id, sub);
                        }
                        TransportControl::Unsubscribe(id) => {
                            trace!("Deregistering subscription {}", id);
                            self.active_subscriptions.remove(&id);
                        }
                    }
                }
                Some(msg_result) = stream.next() => {
                    let msg = msg_result.map_err(|e| HaEngineError::WebSocketError(e.to_string()))?;

                    let Message::Text(_) = msg else {
                        match msg {
                            Message::Ping(_) => trace!("Received Ping frame from HA"),
                            Message::Pong(_) => trace!("Received Pong frame from HA"),
                            Message::Close(c) => {
                                warn!("HA closed connection cleanly: {:?}", c);
                                return Err(HaEngineError::WebSocketError("Clean disconnect".into()));
                            }
                            Message::Binary(_) => warn!("Received unexpected binary frame"),
                            Message::Frame(_) => {}
                            _ => {}
                        }
                        continue;
                    };

                    let ha_message = Handshake::parse_tungstenite_text(msg)?;
                    self.process_incoming_message(ha_message);
                }
            }
        }
    }

    fn process_incoming_message(&mut self, ha_message: HaMessage) {
        match ha_message {
            HaMessage::Event(event) => {
                if let Some(sub) = self.active_subscriptions.get(&event.id) {
                    let _ = sub.event_sender.send(event);
                } else {
                    warn!("Received orphan event for ID {}: {:?}", event.id, event);
                }
            }
            HaMessage::Result(result) => {
                debug!("Received result for command ID: {}", result.id);

                if let Some(tracked_cmd) = self.pending_commands.remove(&result.id) {
                    let _ = tracked_cmd.response_channel.send(result.result());
                } else {
                    warn!(
                        "Received result for unknown command ID {}: {:?}",
                        result.id, result
                    );
                }
            }
            HaMessage::AuthRequired { .. }
            | HaMessage::AuthOk { .. }
            | HaMessage::AuthInvalid { .. } => {
                warn!(
                    "Received unexpected Auth packet during active loop: {:?}",
                    ha_message
                );
            }
            HaMessage::Unknown(raw) => {
                warn!("Received unmapped JSON structure: {}", raw);
            }
        }
    }

    async fn replay_active_state(&mut self, socket: &mut HaWebSocketStream) {
        let total = self.pending_commands.len() + self.active_subscriptions.len();
        if total == 0 {
            return;
        }

        warn!(
            "Rescuing {} stateful items from previous connection drop...",
            total
        );

        for cmd in self.pending_commands.values() {
            debug!("Replaying command ID: {}", cmd.id);
            let _ = socket
                .send(Message::Text(cmd.raw_json.clone().into()))
                .await;
        }

        for sub in self.active_subscriptions.values() {
            debug!("Replaying subscription ID: {}", sub.id);
            let _ = socket
                .send(Message::Text(sub.raw_json.clone().into()))
                .await;
        }

        info!("Finished replaying background state.");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::sync::{broadcast, oneshot};

    fn create_test_engine() -> (HaEngine, watch::Receiver<HaConnectionState>) {
        let (_cmd_tx, cmd_rx) = mpsc::channel(10);
        let (state_tx, state_rx) = watch::channel(HaConnectionState::Disconnected);

        let engine = HaEngine::new("ws://test".into(), "token".into(), cmd_rx, state_tx);

        (engine, state_rx)
    }

    #[tokio::test]
    async fn test_process_incoming_result_routes_to_oneshot() {
        let (mut engine, _) = create_test_engine();
        let (response_tx, response_rx) = oneshot::channel();

        let cmd = TrackedCommand {
            id: 42,
            raw_json: "{}".into(),
            response_channel: response_tx,
        };
        engine.pending_commands.insert(42, cmd);

        let fake_ha_response = r#"{
            "id": 42,
            "type": "result",
            "success": true,
            "result": {"light_is_on": true}
        }"#;
        let ha_message: HaMessage = serde_json::from_str(fake_ha_response).unwrap();
        engine.process_incoming_message(ha_message);

        assert_eq!(engine.pending_commands.len(), 0);
        let result = response_rx.await.expect("Channel was dropped!");

        let val = result.expect("HA returned an error instead of success");
        assert_eq!(val["light_is_on"], true);
    }

    #[tokio::test]
    async fn test_process_incoming_event_routes_to_subscription() {
        let (mut engine, _) = create_test_engine();
        let (event_tx, mut event_rx) = broadcast::channel(10);

        let sub = TrackedSubscription {
            id: 1,
            raw_json: "{}".into(),
            event_sender: event_tx,
        };
        engine.active_subscriptions.insert(1, sub);

        let fake_ha_event = r#"{
            "type": "event",
            "event": {
                "event_type": "test_event",
                "data": {},
                "origin": "LOCAL",
                "time_fired": "now",
                "context": {"id": "1"}
            },
            "id": 1
        }"#;
        let ha_message: HaMessage = serde_json::from_str(fake_ha_event).unwrap();
        engine.process_incoming_message(ha_message);

        let received = event_rx.recv().await.expect("Failed to receive");
        assert_eq!(received.id, 1);
        assert_eq!(received.event["event_type"], "test_event");
    }
}
