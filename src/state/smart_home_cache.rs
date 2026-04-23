use dashmap::DashMap;
use futures::Stream;
use std::sync::Arc;
use tokio::time::{Duration, interval};

use crate::api::api::{HaApi, HaApiProvider};
use crate::config::HaConfig;
use crate::state::cached_entity::CachedEntity;
use crate::state::domains::domain::{DomainEntity, TryFromAttributes};
use crate::state::entity_watcher::EntityWatcher;
use crate::state::error::{CacheLayerError, HaStateResult};

/// The `SmartHomeCache` is the core state management layer for the engine.
///
/// 3. **Periodic Recovery**: Periodically re-polls all states. This handles cases where
///    events might have been dropped during a brief network flicker or reconnect.
///    The interval is configurable via `HaConfig`.
#[derive(Clone)]
pub struct SmartHomeCache {
    entities: Arc<DashMap<String, Arc<CachedEntity>>>,
    api: Arc<dyn HaApiProvider>,
    refresh_interval: Option<Duration>,
}

/// Handles for the synchronization loops.
///
/// These handles allow you to control or stop the background synchronization
/// tasks. Dropping this struct will NOT stop the tasks, but calling `.abort()` will.
#[derive(Clone)]
pub struct SyncHandles {
    /// Handle for the polling loop, if enabled.
    poll_handle: Option<tokio::task::AbortHandle>,
    /// Handle for the event loop.
    event_handle: tokio::task::AbortHandle,
}

impl SyncHandles {
    /// Aborts all background synchronization tasks immediately.
    pub fn abort(&self) {
        if let Some(h) = &self.poll_handle {
            h.abort();
        }
        self.event_handle.abort();
    }
}

impl SmartHomeCache {
    /// Creates a new `SmartHomeCache`.
    ///
    /// # Parameters
    /// * `api` - The Home Assistant API provider.
    pub fn new(api: Arc<dyn HaApiProvider>) -> Self {
        Self {
            entities: Arc::new(DashMap::new()),
            api,
            refresh_interval: None,
        }
    }

    /// Sets the interval for periodic cache refreshes.
    pub fn with_refresh_interval(mut self, interval: Option<Duration>) -> Self {
        self.refresh_interval = interval;
        self
    }

    /// Initializes the `SmartHomeCache` with the given configuration.
    ///
    /// # Parameters
    /// * `config` - The Home Assistant configuration.
    ///
    /// # Returns
    /// A tuple containing the `SmartHomeCache` and the `SyncHandles`.
    pub async fn initialize(config: &HaConfig) -> HaStateResult<(Self, SyncHandles)> {
        let api = HaApi::connect(&config).await?;
        let cache = Self::new(Arc::new(api)).with_refresh_interval(config.cache_refresh_interval);

        let initial_states = cache
            .api
            .get_states()
            .await
            .map_err(|e| CacheLayerError::ParseFailed(e.to_string()))?;

        for state in initial_states {
            let container = cache.get_container(&state.entity_id);
            container.apply_update(state).await;
        }

        let handles = cache.start_sync_loops().await?;
        Ok((cache, handles))
    }

    /// Starts the synchronization loops.
    ///
    /// This method starts two background tasks:
    /// - A polling loop that periodically refreshes the cache.
    /// - An event loop that listens for state changes from Home Assistant.
    ///
    /// # Returns
    /// A `SyncHandles` struct containing the handles for the two tasks.
    pub async fn start_sync_loops(&self) -> HaStateResult<SyncHandles> {
        let cache_clone = self.clone();
        let poll_handle = if let Some(refresh_duration) = self.refresh_interval {
            Some(tokio::spawn(async move {
                let mut interval = interval(refresh_duration);
                interval.tick().await;

                loop {
                    interval.tick().await;
                    tracing::debug!("Starting periodic cache refresh...");

                    match cache_clone.api.get_states().await {
                        Ok(all_states) => {
                            let mut update_tasks = Vec::new();
                            for state in all_states {
                                let container = cache_clone.get_container(&state.entity_id);
                                update_tasks.push(tokio::spawn(async move {
                                    container.update_if_newer(state).await;
                                }));
                            }
                            futures::future::join_all(update_tasks).await;
                            tracing::debug!("Periodic cache refresh complete.");
                        }
                        Err(e) => {
                            tracing::error!("Failed to refresh states during polling: {:?}", e);
                        }
                    }
                }
            }))
        } else {
            None
        };

        let mut event_receiver = self.api.subscribe_events("state_changed").await?;
        let ws_cache_clone = self.clone();

        let event_handle = tokio::spawn(async move {
            tracing::info!("WebSocket event listener started.");
            while let Ok(event) = event_receiver.receiver.recv().await {
                if let (Some(entity_id), Some(new_state)) =
                    (event.data.entity_id, event.data.new_state)
                {
                    let container = ws_cache_clone.get_container(&entity_id);
                    container.update_if_newer(new_state).await;
                }
            }
            tracing::warn!("WebSocket event listener loop exited!");
        });

        Ok(SyncHandles {
            poll_handle: poll_handle.map(|h| h.abort_handle()),
            event_handle: event_handle.abort_handle(),
        })
    }

    /// Gets a reference to the `CachedEntity` for the given entity ID.
    ///
    /// If the entity ID is not found, it will be created and inserted into the cache.
    ///
    /// # Parameters
    /// * `entity_id` - The ID of the entity to get.
    ///
    /// # Returns
    /// A reference to the `CachedEntity`.
    pub fn get_container(&self, entity_id: &str) -> Arc<CachedEntity> {
        self.entities
            .entry(entity_id.to_string())
            .or_insert_with(|| Arc::new(CachedEntity::new(entity_id)))
            .value()
            .clone()
    }

    /// Gets the `DomainEntity` for the given entity ID and domain type.
    ///
    /// This method will try to fetch the entity from the cache and if it fails, it will fetch it from the API.
    ///
    /// # Parameters
    /// * `entity_id` - The ID of the entity to get.
    ///
    /// # Returns
    /// A `DomainEntity` containing the entity data if the entity is found and the domain type is correct.
    ///
    /// # Errors
    /// Returns an error if the entity is not found or if the domain type is incorrect.
    pub async fn get<T>(&self, entity_id: &str) -> HaStateResult<DomainEntity<T>>
    where
        T: TryFromAttributes,
    {
        let container = self.get_container(entity_id);

        let api_clone = self.api.clone();
        let eid = entity_id.to_string();

        let fetcher = || async move {
            api_clone
                .get_state(&eid)
                .await
                .map_err(|e| CacheLayerError::ParseFailed(e.to_string()))
        };

        container.get_or_fetch_as(fetcher).await
    }

    /// Returns a stream that yields the entity data whenever it changes.
    ///
    /// This method will perform an initial "fail-fast" check to ensure the entity ID
    /// matches the requested domain type.
    ///
    /// # Parameters
    /// * `entity_id` - The ID of the entity to watch.
    ///
    /// # Returns
    /// A stream of `DomainEntity<T>`.
    ///
    /// # Errors
    /// Returns [`CacheLayerError::WrongDomain`] if the entity ID prefix doesn't match the expected domain for `T`.
    pub fn watch<T>(
        &self,
        entity_id: &str,
    ) -> HaStateResult<impl Stream<Item = DomainEntity<T>> + 'static>
    where
        T: TryFromAttributes + 'static,
    {
        // Fail fast: Ensure the domain is correct before starting the stream
        DomainEntity::<T>::check_domain(entity_id)?;

        let container = self.get_container(entity_id);
        let rx = container.watcher.subscribe();

        Ok(EntityWatcher::new(container, rx).into_stream())
    }

    /// Returns a reference to the `HaApiProvider`.
    pub fn api(&self) -> Arc<dyn HaApiProvider> {
        self.api.clone()
    }

    /// Returns a vector of all entity IDs in the cache.
    pub fn get_entity_ids(&self) -> Vec<String> {
        self.entities.iter().map(|kv| kv.key().clone()).collect()
    }

    /// Returns a reference to the `HassEntity` for the given entity ID.
    ///
    /// If the entity ID is not found, it will return `None`.
    ///
    /// # Parameters
    /// * `entity_id` - The ID of the entity to get.
    ///
    /// # Returns
    /// A reference to the `HassEntity`.
    pub async fn get_entity(&self, entity_id: &str) -> Option<crate::api::types::HassEntity> {
        if let Some(container) = self.entities.get(entity_id) {
            container.get_state().await
        } else {
            None
        }
    }
}
