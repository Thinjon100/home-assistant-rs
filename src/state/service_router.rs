use crate::{
    api::{
        api::{HaApiProvider, HaApiProviderGenerics},
        error::HaApiResult,
    },
    state::{
        domains::{
            ClimateServices, FanServices, InputBooleanServices, InputNumberServices,
            InputSelectServices, InputTextServices, LightServices, LockServices, NotifyServices,
            SelectServices, SwitchServices, WeatherServices,
        },
        error::HaStateResult,
        smart_home_cache::SmartHomeCache,
    },
    telemetry::TelemetryHandle,
};
use async_trait::async_trait;
use serde_json::Value;
use std::sync::Arc;
use tracing::{info, warn};

/// The outcome of a [`ServiceGuard`] check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ServiceGuardOutcome {
    /// The service call is allowed to proceed.
    Allow,
    /// The service call should be silently skipped (returns `Ok(())`).
    SilentSkip,
    /// The service call is denied (returns an error).
    Deny(String),
}

/// A trait for intercepting and guarding service calls.
#[async_trait]
pub trait ServiceGuard: Send + Sync {
    /// Checks if a service call should be allowed to proceed.
    async fn check(&self, domain: &str, service: &str) -> ServiceGuardOutcome;
}

/// A collection of [`ServiceGuard`]s that are checked in sequence.
pub struct ServiceGuardCollection {
    guards: Vec<Arc<dyn ServiceGuard>>,
}

impl ServiceGuardCollection {
    /// Creates a new empty guard collection.
    pub fn new() -> Self {
        Self { guards: Vec::new() }
    }

    /// Adds a guard to the collection.
    pub fn add(mut self, guard: Arc<dyn ServiceGuard>) -> Self {
        self.guards.push(guard);
        self
    }
}

impl Default for ServiceGuardCollection {
    fn default() -> Self {
        Self::new()
    }
}

impl From<Vec<Arc<dyn ServiceGuard>>> for ServiceGuardCollection {
    fn from(guards: Vec<Arc<dyn ServiceGuard>>) -> Self {
        Self { guards }
    }
}

#[async_trait]
impl ServiceGuard for ServiceGuardCollection {
    async fn check(&self, domain: &str, service: &str) -> ServiceGuardOutcome {
        let mut final_outcome = ServiceGuardOutcome::Allow;

        for guard in &self.guards {
            match guard.check(domain, service).await {
                ServiceGuardOutcome::Deny(reason) => return ServiceGuardOutcome::Deny(reason),
                ServiceGuardOutcome::SilentSkip => {
                    final_outcome = ServiceGuardOutcome::SilentSkip;
                }
                ServiceGuardOutcome::Allow => {}
            }
        }

        final_outcome
    }
}

/// A trait for handling service calls to Home Assistant.
#[async_trait]
pub trait ServiceCallHandler: Send + Sync {
    /// Calls a service in Home Assistant.
    async fn call_service(
        &self,
        domain: &str,
        service: &str,
        service_data: Option<Value>,
        target: Option<Value>,
    ) -> HaApiResult<()>;

    /// Calls a service in Home Assistant and returns the response.
    async fn call_service_with_response(
        &self,
        domain: &str,
        service: &str,
        service_data: Option<Value>,
        target: Option<Value>,
    ) -> HaStateResult<Value>;
}

/// A service router that can call services in Home Assistant.
/// It uses a `ServiceCallHandler` trait to abstract the underlying API implementation.
#[derive(Clone)]
pub struct ServiceRouter {
    api: Arc<dyn HaApiProvider>,
    #[allow(dead_code)]
    cache: SmartHomeCache,
    telemetry: TelemetryHandle,
    guard: Option<Arc<dyn ServiceGuard>>,

    // Stateful services instantiated once
    climate_svc: Arc<ClimateServices>,
    fan_svc: Arc<FanServices>,
    input_boolean_svc: Arc<InputBooleanServices>,
    input_number_svc: Arc<InputNumberServices>,
    input_text_svc: Arc<InputTextServices>,
    input_select_svc: Arc<InputSelectServices>,
    light_svc: Arc<LightServices>,
    lock_svc: Arc<LockServices>,
    notify_svc: Arc<NotifyServices>,
    select_svc: Arc<SelectServices>,
    switch_svc: Arc<SwitchServices>,
    weather_svc: Arc<WeatherServices>,
}

impl ServiceRouter {
    /// Creates a new `ServiceRouter`.
    pub fn new(
        api: Arc<dyn HaApiProvider>,
        cache: SmartHomeCache,
        telemetry: TelemetryHandle,
        guard: Option<Arc<dyn ServiceGuard>>,
    ) -> Arc<Self> {
        Arc::new_cyclic(|weak| {
            // Create a type-erased handler using the Weak reference to Self
            let handler: Arc<dyn ServiceCallHandler> = Arc::new(ServiceCallWrapper {
                inner: weak.clone(),
            });

            Self {
                api,
                cache,
                telemetry,
                guard,
                climate_svc: Arc::new(ClimateServices::new(handler.clone())),
                fan_svc: Arc::new(FanServices::new(handler.clone())),
                input_boolean_svc: Arc::new(InputBooleanServices::new(handler.clone())),
                input_number_svc: Arc::new(InputNumberServices::new(handler.clone())),
                input_text_svc: Arc::new(InputTextServices::new(handler.clone())),
                input_select_svc: Arc::new(InputSelectServices::new(handler.clone())),
                light_svc: Arc::new(LightServices::new(handler.clone())),
                lock_svc: Arc::new(LockServices::new(handler.clone())),
                notify_svc: Arc::new(NotifyServices::new(handler.clone())),
                select_svc: Arc::new(SelectServices::new(handler.clone())),
                switch_svc: Arc::new(SwitchServices::new(handler.clone())),
                weather_svc: Arc::new(WeatherServices::new(handler.clone())),
            }
        })
    }

    /// Returns a reference to the climate services.
    pub fn climate(&self) -> Arc<ClimateServices> {
        self.climate_svc.clone()
    }

    /// Returns a reference to the fan services.
    pub fn fan(&self) -> Arc<FanServices> {
        self.fan_svc.clone()
    }

    /// Returns a reference to the input boolean services.
    pub fn input_boolean(&self) -> Arc<InputBooleanServices> {
        self.input_boolean_svc.clone()
    }

    /// Returns a reference to the input number services.
    pub fn input_number(&self) -> Arc<InputNumberServices> {
        self.input_number_svc.clone()
    }

    /// Returns a reference to the input text services.
    pub fn input_text(&self) -> Arc<InputTextServices> {
        self.input_text_svc.clone()
    }

    /// Returns a reference to the input select services.
    pub fn input_select(&self) -> Arc<InputSelectServices> {
        self.input_select_svc.clone()
    }

    /// Returns a reference to the light services.
    pub fn light(&self) -> Arc<LightServices> {
        self.light_svc.clone()
    }

    /// Returns a reference to the lock services.
    pub fn lock(&self) -> Arc<LockServices> {
        self.lock_svc.clone()
    }

    /// Returns a reference to the notify services.
    pub fn notify(&self) -> Arc<NotifyServices> {
        self.notify_svc.clone()
    }

    /// Returns a reference to the select services.
    pub fn select(&self) -> Arc<SelectServices> {
        self.select_svc.clone()
    }

    /// Returns a reference to the switch services.
    pub fn switch(&self) -> Arc<SwitchServices> {
        self.switch_svc.clone()
    }

    /// Returns a reference to the weather services.
    pub fn weather(&self) -> Arc<WeatherServices> {
        self.weather_svc.clone()
    }

    /// Calls a service in Home Assistant.
    ///
    /// This method will check the configured [`ServiceGuard`] before making the call.
    ///
    /// # Parameters
    /// * `domain` - The domain of the service to call.
    /// * `service` - The name of the service to call.
    /// * `service_data` - The data to pass to the service.
    /// * `target` - The target of the service.
    ///
    pub async fn call_service(
        &self,
        domain: &str,
        service: &str,
        service_data: Option<Value>,
        target: Option<Value>,
    ) -> HaApiResult<()> {
        if let Some(guard) = &self.guard {
            match guard.check(domain, service).await {
                ServiceGuardOutcome::Allow => {}
                ServiceGuardOutcome::SilentSkip => {
                    warn!(
                        "Service call {}.{} skipped by ServiceGuard.",
                        domain, service
                    );
                    return Ok(());
                }
                ServiceGuardOutcome::Deny(reason) => {
                    return Err(crate::api::error::HaApiError::ServiceBlocked(reason));
                }
            }
        }

        info!(
            "Calling service: {}.{} with {:?}",
            domain, service, service_data
        );

        // Record metric
        self.telemetry.record_service_call(domain, service);

        self.api
            .call_service(domain, service, service_data, target)
            .await
    }

    /// Calls a service in Home Assistant and returns the response.
    ///
    /// This method will check the configured [`ServiceGuard`] before making the call.
    pub async fn call_service_with_response(
        &self,
        domain: &str,
        service: &str,
        service_data: Option<Value>,
        target: Option<Value>,
    ) -> HaStateResult<Value> {
        if let Some(guard) = &self.guard {
            match guard.check(domain, service).await {
                ServiceGuardOutcome::Allow => {}
                ServiceGuardOutcome::SilentSkip => {
                    warn!(
                        "Service call {}.{} skipped by ServiceGuard.",
                        domain, service
                    );
                    // For response-based calls, a skip might be problematic if the caller expects data.
                    // But we follow the "SilentSkip" intent here.
                    return Err(crate::state::error::CacheLayerError::ServiceBlocked(
                        "Service call skipped by guard".into(),
                    ));
                }
                ServiceGuardOutcome::Deny(reason) => {
                    return Err(crate::state::error::CacheLayerError::ServiceBlocked(reason));
                }
            }
        }

        info!(
            "Calling service (with response): {}.{} with {:?}",
            domain, service, service_data
        );

        // Record metric
        self.telemetry.record_service_response(domain, service);

        self.api
            .call_service_with_response::<Value>(domain, service, service_data, target)
            .await
            .map_err(|e: crate::api::error::HaApiError| {
                crate::state::error::CacheLayerError::ApiError(e)
            })
    }
}

struct ServiceCallWrapper {
    inner: std::sync::Weak<ServiceRouter>,
}

#[async_trait]
impl ServiceCallHandler for ServiceCallWrapper {
    async fn call_service(
        &self,
        domain: &str,
        service: &str,
        service_data: Option<Value>,
        target: Option<Value>,
    ) -> HaApiResult<()> {
        if let Some(router) = self.inner.upgrade() {
            router
                .call_service(domain, service, service_data, target)
                .await
        } else {
            warn!("ServiceRouter dropped during call_service");
            Ok(())
        }
    }

    async fn call_service_with_response(
        &self,
        domain: &str,
        service: &str,
        service_data: Option<Value>,
        target: Option<Value>,
    ) -> HaStateResult<Value> {
        if let Some(router) = self.inner.upgrade() {
            router
                .call_service_with_response(domain, service, service_data, target)
                .await
        } else {
            Err(crate::state::error::CacheLayerError::ServiceBlocked(
                "ServiceRouter dropped".into(),
            ))
        }
    }
}
