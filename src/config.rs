use std::{
    str::FromStr,
    sync::{Arc, atomic::AtomicBool},
};
use thiserror::Error;
use url::Url;

/// Configuration required to connect to the Home Assistant API.
#[derive(Debug, Clone)]
pub struct HaConfig {
    /// The base HTTP(S) URL (e.g., "<http://homeassistant.local:8123>")
    pub base_url: String,

    /// The Long-Lived Access Token for authentication
    pub token: String,

    /// Enable dry-run mode (No service calls to Home Assistant)
    pub dry_run: Arc<AtomicBool>,

    /// Optional telemetry provider
    pub telemetry: Option<crate::telemetry::TelemetryHandle>,
}

/// Errors that can occur when creating or parsing `HaConfig`.
#[derive(Debug, Error)]
pub enum HaConfigError {
    /// The base URL cannot be empty.
    #[error("The base URL cannot be empty")]
    EmptyUrl,

    /// The URL is invalid.
    #[error("The URL '{0}' is invalid")]
    InvalidUrl(String),

    /// The URL must use the http:// or https:// scheme.
    #[error("The URL '{0}' must use the http:// or https:// scheme")]
    InvalidUrlScheme(String),

    /// The token cannot be empty.
    #[error("The token cannot be empty")]
    EmptyToken,
}

impl HaConfig {
    /// Creates a new HaConfig instance.
    ///
    /// # Arguments
    ///
    /// * `base_url` - The base HTTP(S) URL (e.g., "<http://homeassistant.local:8123>")
    /// * `token` - The Long-Lived Access Token for authentication
    /// * `dry_run` - Enable dry-run mode (No service calls to Home Assistant)
    /// * `telemetry` - Optional telemetry provider
    ///
    /// # Returns
    ///
    /// Returns `Ok(HaConfig)` if the configuration is valid, otherwise returns an `HaConfigError`.
    pub fn new(
        base_url: String,
        token: String,
        dry_run: Arc<AtomicBool>,
        telemetry: Option<crate::telemetry::TelemetryHandle>,
    ) -> Result<Self, HaConfigError> {
        if base_url.is_empty() {
            return Err(HaConfigError::EmptyUrl);
        }

        let parsed_url = match Url::from_str(&base_url) {
            Ok(u) => u,
            Err(_) => return Err(HaConfigError::InvalidUrl(base_url)),
        };

        // Ensure the scheme is either http or https
        if parsed_url.scheme() != "http" && parsed_url.scheme() != "https" {
            return Err(HaConfigError::InvalidUrlScheme(base_url));
        }

        if token.is_empty() {
            return Err(HaConfigError::EmptyToken);
        }

        // Strip trailing slash if present to make helper methods clean
        let base_url = base_url.trim_end_matches('/').to_string();

        Ok(Self {
            base_url,
            token,
            dry_run,
            telemetry,
        })
    }

    /// Creates a basic HaConfig with dry_run disabled and no telemetry.
    pub fn new_basic(base_url: String, token: String) -> Result<Self, HaConfigError> {
        Self::new(base_url, token, Arc::new(AtomicBool::new(false)), None)
    }

    /// Derives the WebSocket URL from the base URL.
    pub fn websocket_url(&self) -> String {
        let ws_scheme = if self.base_url.starts_with("https") {
            "wss"
        } else {
            "ws"
        };

        // Find the index after the scheme (e.g., after "http://" or "https://")
        let offset = self.base_url.find("://").unwrap_or(0);
        format!(
            "{}://{}/api/websocket",
            ws_scheme,
            &self.base_url[offset + 3..]
        )
    }

    /// Derives the REST API base URL from the base URL.
    pub fn rest_api_url(&self) -> String {
        format!("{}/api/", self.base_url)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_haconfig_new() {
        let base_url = "http://localhost:8123".to_string();
        let token = "super_secret_token".to_string();
        let dry_run = Arc::new(AtomicBool::new(false));

        let config = HaConfig::new(base_url.clone(), token.clone(), dry_run.clone(), None)
            .expect("Failed to create valid config");

        assert_eq!(config.base_url, base_url);
        assert_eq!(config.token, token);
    }

    #[test]
    fn test_haconfig_url_helpers() {
        let dry_run = Arc::new(AtomicBool::new(false));
        let config = HaConfig::new(
            "http://192.168.1.10:8123".into(),
            "token".into(),
            dry_run,
            None,
        )
        .unwrap();
        assert_eq!(
            config.websocket_url(),
            "ws://192.168.1.10:8123/api/websocket"
        );
        assert_eq!(config.rest_api_url(), "http://192.168.1.10:8123/api/");

        let dry_run_secure = Arc::new(AtomicBool::new(false));
        let secure_config = HaConfig::new(
            "https://myha.duckdns.org".into(),
            "token".into(),
            dry_run_secure,
            None,
        )
        .unwrap();
        assert_eq!(
            secure_config.websocket_url(),
            "wss://myha.duckdns.org/api/websocket"
        );
        assert_eq!(
            secure_config.rest_api_url(),
            "https://myha.duckdns.org/api/"
        );
    }

    #[test]
    fn test_haconfig_empty_url() {
        let dry_run = Arc::new(AtomicBool::new(false));
        let result = HaConfig::new("".to_string(), "token".to_string(), dry_run, None);
        assert!(matches!(result, Err(HaConfigError::EmptyUrl)));
    }

    #[test]
    fn test_haconfig_invalid_url() {
        let dry_run = Arc::new(AtomicBool::new(false));
        let result = HaConfig::new(
            "not a valid url".to_string(),
            "token".to_string(),
            dry_run,
            None,
        );
        assert!(matches!(result, Err(HaConfigError::InvalidUrl(_))));
    }

    #[test]
    fn test_haconfig_invalid_scheme() {
        let dry_run = Arc::new(AtomicBool::new(false));
        let result = HaConfig::new(
            "ws://localhost".to_string(),
            "token".to_string(),
            dry_run,
            None,
        );
        assert!(matches!(result, Err(HaConfigError::InvalidUrlScheme(_))));
    }

    #[test]
    fn test_haconfig_empty_token() {
        let dry_run = Arc::new(AtomicBool::new(false));
        let result = HaConfig::new(
            "http://localhost".to_string(),
            "".to_string(),
            dry_run,
            None,
        );
        assert!(matches!(result, Err(HaConfigError::EmptyToken)));
    }
}
