use std::sync::Arc;
use async_trait::async_trait;

/// A trait for recording telemetry and metrics from the Home Assistant Engine.
///
/// By implementing this trait, consumers of the library can hook into internal
/// events (like API calls and service executions) to record metrics in their
/// preferred backend (e.g., InfluxDB, Prometheus, or simple logging).
#[async_trait]
pub trait HaTelemetry: Send + Sync + std::fmt::Debug {
    /// Recorded when a Home Assistant API call is completed.
    ///
    /// * `service`: The name of the API operation (e.g., "get_states").
    /// * `duration_ms`: The time taken for the call to complete.
    /// * `entity_count`: The number of entities involved (if applicable, else -1).
    fn record_api_call(&self, service: &str, duration_ms: u64, entity_count: i64);

    /// Recorded when a Home Assistant service is called.
    ///
    /// * `domain`: The domain of the service (e.g., "light").
    /// * `service`: The service being called (e.g., "turn_on").
    fn record_service_call(&self, domain: &str, service: &str);

    /// Recorded when a Home Assistant service call returns a response.
    ///
    /// * `domain`: The domain of the service.
    /// * `service`: The service name.
    fn record_service_response(&self, domain: &str, service: &str);
}

/// A default implementation of `HaTelemetry` that does nothing.
///
/// Useful for testing or for users who do not need telemetry.
#[derive(Debug)]
pub struct NoOpTelemetry;

#[async_trait]
impl HaTelemetry for NoOpTelemetry {
    fn record_api_call(&self, _service: &str, _duration_ms: u64, _entity_count: i64) {}
    fn record_service_call(&self, _domain: &str, _service: &str) {}
    fn record_service_response(&self, _domain: &str, _service: &str) {}
}

/// A thread-safe handle to a telemetry provider.
pub type TelemetryHandle = Arc<dyn HaTelemetry>;
