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
        vsr::VirtualStateRegistry,
    },
    telemetry::TelemetryHandle,
};
use async_trait::async_trait;
use serde_json::Value;
use std::collections::HashMap;
use std::sync::Arc;
use tracing::{info, warn};

/// The lifecycle status of an automation effect, which determines its default behavior.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EffectStatus {
    /// Experimental: Disabled by default. Must be explicitly enabled in configuration.
    Experimental,
    /// Stable: Enabled by default. Runs unless explicitly disabled in configuration.
    Stable,
}

/// A trait for handling service calls to Home Assistant.
#[async_trait]
pub trait ServiceCallHandler: Send + Sync {
    /// Calls a service in Home Assistant.
    async fn call_service(
        &self,
        domain: &str,
        service: &str,
        status: EffectStatus,
        service_data: Option<Value>,
        target: Option<Value>,
    ) -> HaApiResult<()>;

    /// Calls a service in Home Assistant and returns the response.
    async fn call_service_with_response(
        &self,
        domain: &str,
        service: &str,
        status: EffectStatus,
        service_data: Option<Value>,
        target: Option<Value>,
    ) -> HaStateResult<Value>;
}

/// A service router that can call services in Home Assistant.
/// It uses a `ServiceCallHandler` trait to abstract the underlying API implementation.
#[derive(Clone)]
pub struct ServiceRouter {
    api: Arc<dyn HaApiProvider>,
    vsr: VirtualStateRegistry,
    #[allow(dead_code)]
    cache: SmartHomeCache,
    telemetry: TelemetryHandle,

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
        vsr: VirtualStateRegistry,
        cache: SmartHomeCache,
        telemetry: TelemetryHandle,
    ) -> Arc<Self> {
        Arc::new_cyclic(|weak| {
            // Create a type-erased handler using the Weak reference to Self
            let handler: Arc<dyn ServiceCallHandler> = Arc::new(ServiceCallWrapper {
                inner: weak.clone(),
            });

            Self {
                api,
                vsr,
                cache,
                telemetry,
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
    /// It will check if the effect is enabled in the Virtual State Registry before calling the service.
    /// If the effect is not enabled, it will not call the service.
    ///
    /// # Parameters
    /// * `domain` - The domain of the service to call.
    /// * `service` - The name of the service to call.
    /// * `status` - The lifecycle status of the effect.
    /// * `service_data` - The data to pass to the service.
    /// * `target` - The target of the service.
    ///
    /// # Errors
    /// Returns an error if the effect is not enabled or if the service call fails.
    pub async fn call_service(
        &self,
        domain: &str,
        service: &str,
        status: EffectStatus,
        service_data: Option<Value>,
        target: Option<Value>,
    ) -> HaApiResult<()> {
        let toggle_id = format!("{}.{}", domain, service);
        if !self.is_effect_enabled(&toggle_id, status).await {
            warn!(
                "Service call {}.{} (status: {:?}) skipped because effect toggle '{}' is disabled.",
                domain, service, status, toggle_id
            );
            return Ok(());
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
    /// It will check if the effect is enabled in the Virtual State Registry before calling the service.
    /// If the effect is not enabled, it will not call the service.
    ///
    /// # Parameters
    /// * `domain` - The domain of the service to call.
    /// * `service` - The name of the service to call.
    /// * `status` - The lifecycle status of the effect.
    /// * `service_data` - The data to pass to the service.
    /// * `target` - The target of the service.
    ///
    /// # Errors
    /// Returns an error if the effect is not enabled or if the service call fails.
    pub async fn call_service_with_response(
        &self,
        domain: &str,
        service: &str,
        status: EffectStatus,
        service_data: Option<Value>,
        target: Option<Value>,
    ) -> HaStateResult<Value> {
        let toggle_id = format!("{}.{}", domain, service);
        if !self.is_effect_enabled(&toggle_id, status).await {
            warn!(
                "Service call {}.{} (status: {:?}) skipped because effect toggle '{}' is disabled.",
                domain, service, status, toggle_id
            );
            return Err(crate::state::error::CacheLayerError::ParseFailed(format!(
                "Effect {}.{} disabled",
                domain, service
            )));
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
                crate::state::error::CacheLayerError::ParseFailed(e.to_string())
            })
    }

    /// Checks if a specific automation effect is enabled based on its status and configuration overrides.
    pub async fn is_effect_enabled(&self, id: &str, status: EffectStatus) -> bool {
        let toggles: HashMap<String, bool> = self
            .vsr
            .get_raw::<HashMap<String, bool>>("sys.effect_toggles")
            .await
            .unwrap_or(None)
            .unwrap_or_default();

        match (toggles.get(id), status) {
            (Some(&enabled), _) => enabled, // VSR (settings.json) wins
            (None, EffectStatus::Experimental) => false, // Default off
            (None, EffectStatus::Stable) => true, // Default on
        }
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
        status: EffectStatus,
        service_data: Option<Value>,
        target: Option<Value>,
    ) -> HaApiResult<()> {
        if let Some(router) = self.inner.upgrade() {
            router
                .call_service(domain, service, status, service_data, target)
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
        status: EffectStatus,
        service_data: Option<Value>,
        target: Option<Value>,
    ) -> HaStateResult<Value> {
        if let Some(router) = self.inner.upgrade() {
            router
                .call_service_with_response(domain, service, status, service_data, target)
                .await
        } else {
            Err(crate::state::error::CacheLayerError::ParseFailed(
                "ServiceRouter dropped".into(),
            ))
        }
    }
}
