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
    },
    telemetry::TelemetryHandle,
};
use async_trait::async_trait;
use serde_json::Value;
use std::sync::Arc;
use tracing::{info, warn};

use super::service_guard::{ServiceGuard, ServiceGuardOutcome};

/// A trait for handling service calls to Home Assistant.
#[async_trait]
pub trait ServiceCallHandler: Send + Sync {
    /// Calls a service in Home Assistant that returns no result
    ///
    /// # Parameters
    /// * `domain` - The domain of the service to call.
    /// * `service` - The name of the service to call.
    /// * `service_data` - The data to pass to the service.
    /// * `target` - The target of the service.
    async fn call_service(
        &self,
        domain: &str,
        service: &str,
        service_data: Option<Value>,
        target: Option<Value>,
    ) -> HaApiResult<()>;

    /// Calls a service in Home Assistant and returns the response.
    ///
    /// This method is used for services that return a result, such as `get_states`.
    ///
    /// # Parameters
    /// * `domain` - The domain of the service to call.
    /// * `service` - The name of the service to call.
    /// * `service_data` - The data to pass to the service.
    /// * `target` - The target of the service.
    async fn call_service_with_response(
        &self,
        domain: &str,
        service: &str,
        service_data: Option<Value>,
        target: Option<Value>,
    ) -> HaStateResult<Value>;
}

// ----------------------------------------------------------------------------
// Domain Registration
// ----------------------------------------------------------------------------
// To add support for a new domain, add it to the list below.
// Format: <method_name> => <ServicesType>
// ----------------------------------------------------------------------------
macro_rules! register_services {
    ($($name:ident => $svc_type:ident),* $(,)?) => {
        #[derive(Clone)]
        pub(crate) struct ServicesContainer {
            $($name: Arc<$svc_type>,)*
        }

        impl ServicesContainer {
            /// Creates a new container for all service groups.
            pub(crate) fn new(handler: Arc<dyn ServiceCallHandler>) -> Self {
                Self {
                    $($name: Arc::new($svc_type::new(handler.clone())),)*
                }
            }
        }

        impl ServiceRouter {
            $(
                #[doc = concat!("Returns an instance of [`", stringify!($svc_type), "`] for calling services in the `", stringify!($name), "` domain.")]
                pub fn $name(&self) -> Arc<$svc_type> {
                    self.services.$name.clone()
                }
            )*
        }
    }
}

// ----------------------------------------------------------------------------
// Domain Registration
// ----------------------------------------------------------------------------
// To add support for a new domain, add it to the list below.
// Format: <method_name> => <ServicesType>
// ----------------------------------------------------------------------------
register_services! {
    climate => ClimateServices,
    fan => FanServices,
    input_boolean => InputBooleanServices,
    input_number => InputNumberServices,
    input_text => InputTextServices,
    input_select => InputSelectServices,
    light => LightServices,
    lock => LockServices,
    notify => NotifyServices,
    select => SelectServices,
    switch => SwitchServices,
    weather => WeatherServices,
}

/// A service router that can call services in Home Assistant.
/// It uses a `ServiceCallHandler` trait to abstract the underlying API implementation.
#[derive(Clone)]
pub struct ServiceRouter {
    api: Arc<dyn HaApiProvider>,
    telemetry: TelemetryHandle,
    guard: Option<Arc<dyn ServiceGuard>>,
    services: ServicesContainer,
}

impl ServiceRouter {
    /// Creates a new `ServiceRouter`.
    ///
    /// # Parameters
    /// * `api` - The API provider.
    /// * `telemetry` - The telemetry handle.
    /// * `guard` - The service guard.
    ///
    /// # Returns
    /// A new `ServiceRouter`.
    pub fn new(
        api: Arc<dyn HaApiProvider>,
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
                telemetry,
                guard,
                services: ServicesContainer::new(handler),
            }
        })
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
