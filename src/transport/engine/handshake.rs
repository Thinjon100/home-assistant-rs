use futures_util::{SinkExt, StreamExt};
use tokio::net::TcpStream;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream, connect_async};
use tracing::{debug, info, instrument, warn};

use crate::transport::error::{HaEngineError, HaResult};
use crate::transport::types::protocol::{AuthPayload, HaMessage};

pub type HaWebSocketStream = WebSocketStream<MaybeTlsStream<TcpStream>>;

pub(crate) struct Handshake;

impl Handshake {
    /// Establishes the socket and handles the AuthRequired/AuthOk handshake
    #[instrument(fields(url = %url), err)]
    pub(crate) async fn connect_and_auth(url: &str, token: &str) -> HaResult<HaWebSocketStream> {
        debug!("Initiating raw TCP/TLS connection...");

        let (mut socket, _) = connect_async(url)
            .await
            .map_err(|e| HaEngineError::WebSocketError(e.to_string()))?;

        debug!("TCP connected. Awaiting AuthRequired payload...");

        let ha_msg = Self::receive_parsed_text_message(&mut socket).await?;

        let HaMessage::AuthRequired { ha_version } = ha_msg else {
            return Err(HaEngineError::ProtocolError(format!(
                "Expected AuthRequired, got unexpected message: {:?}",
                ha_msg
            )));
        };

        info!(%ha_version, "Server requested auth. Sending token...");

        let auth_payload = AuthPayload::new(token.to_string());
        let auth_json = serde_json::to_string(&auth_payload)?;

        socket
            .send(Message::Text(auth_json.into()))
            .await
            .map_err(|e| HaEngineError::WebSocketError(e.to_string()))?;

        debug!("Token transmitted. Awaiting AuthOk...");

        let ha_msg = Self::receive_parsed_text_message(&mut socket).await?;

        match ha_msg {
            HaMessage::AuthOk { ha_version } => {
                info!(%ha_version, "Home Assistant accepted the token!");
                Ok(socket)
            }
            HaMessage::AuthInvalid { message } => {
                warn!("Home Assistant rejected the token: {}", message);
                Err(HaEngineError::AuthenticationFailed)
            }
            _ => Err(HaEngineError::ProtocolError(format!(
                "Expected Auth verdict, got: {:?}",
                ha_msg
            ))),
        }
    }

    pub(crate) async fn receive_parsed_text_message(socket: &mut HaWebSocketStream) -> HaResult<HaMessage> {
        let msg_result = socket.next().await.ok_or_else(|| {
            HaEngineError::ProtocolError(
                "Socket closed unexpectedly while waiting for message".into(),
            )
        })?;

        let msg = msg_result.map_err(|e| HaEngineError::WebSocketError(e.to_string()))?;
        Self::parse_tungstenite_text(msg)
    }

    pub(crate) fn parse_tungstenite_text(msg: Message) -> HaResult<HaMessage> {
        let Message::Text(text) = msg else {
            return Err(HaEngineError::WebSocketError(
                "Expected text frame for HA Message".into(),
            ));
        };
        Ok(serde_json::from_str::<HaMessage>(&text)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio_tungstenite::tungstenite::Message;

    #[test]
    fn test_parse_valid_text_message() {
        let raw_json = r#"{"type": "auth_ok", "ha_version": "2026.2.0"}"#;
        let msg = Message::Text(raw_json.into());
        let result = Handshake::parse_tungstenite_text(msg).unwrap();

        match result {
            HaMessage::AuthOk { ha_version } => assert_eq!(ha_version, "2026.2.0"),
            _ => panic!("Expected AuthOk variant!"),
        }
    }
}
