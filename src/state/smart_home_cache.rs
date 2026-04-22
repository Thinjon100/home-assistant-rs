use dashmap::DashMap;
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
/// ### Synchronization Strategy (Three-Phase)
/// To ensure "eventual consistency" with Home Assistant, the cache uses three decoupled mechanisms:
/// 1. **Initial Population**: During `initialize`, it performs a bulk REST/WS fetch to warm the cache.
/// 2. **Real-time Updates**: It listens to a persistent WebSocket stream for `state_changed` events.
/// 3. **Periodic Recovery**: Every 60 seconds, it re-polls all states. This handles cases where
///    events might have been dropped during a brief network flicker or reconnect.
#[derive(Clone)]
pub struct SmartHomeCache {
    entities: Arc<DashMap<String, Arc<CachedEntity>>>,
    api: Arc<dyn HaApiProvider>,
}

pub struct SyncHandles {
    pub poll_handle: tokio::task::JoinHandle<()>,
    pub event_handle: tokio::task::JoinHandle<()>,
}

impl SmartHomeCache {
    const REFRESH_INTERVAL: Duration = Duration::from_secs(600);

    pub fn new(api: Arc<dyn HaApiProvider>) -> Self {
        Self {
            entities: Arc::new(DashMap::new()),
            api,
        }
    }

    pub async fn initialize(config: &HaConfig) -> HaStateResult<(Self, SyncHandles)> {
        let api = HaApi::connect(&config).await?;
        let cache = Self::new(Arc::new(api));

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

    pub async fn start_sync_loops(&self) -> HaStateResult<SyncHandles> {
        let cache_clone = self.clone();
        let poll_handle = tokio::spawn(async move {
            let mut interval = interval(Self::REFRESH_INTERVAL);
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
        });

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
            poll_handle,
            event_handle,
        })
    }

    pub fn get_container(&self, entity_id: &str) -> Arc<CachedEntity> {
        self.entities
            .entry(entity_id.to_string())
            .or_insert_with(|| Arc::new(CachedEntity::new(entity_id)))
            .value()
            .clone()
    }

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

    pub fn watcher<T>(&self, entity_id: &str) -> EntityWatcher<T>
    where
        T: TryFromAttributes,
    {
        let container = self.get_container(entity_id);
        let rx = container.watcher.subscribe();

        EntityWatcher::new(container, rx)
    }

    pub fn api(&self) -> Arc<dyn HaApiProvider> {
        self.api.clone()
    }

    pub fn get_entity_ids(&self) -> Vec<String> {
        self.entities.iter().map(|kv| kv.key().clone()).collect()
    }

    pub async fn get_entity(&self, entity_id: &str) -> Option<crate::api::types::HassEntity> {
        if let Some(container) = self.entities.get(entity_id) {
            container.get_state().await
        } else {
            None
        }
    }
}
