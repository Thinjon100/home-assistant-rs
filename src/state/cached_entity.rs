use tokio::sync::{RwLock, watch};

use crate::{
    api::types::HassEntity,
    state::{
        domains::domain::{DomainEntity, TryFromAttributes},
        error::{CacheLayerError, HaStateResult},
    },
};

pub struct CachedEntity {
    pub entity_id: String,
    state: RwLock<Option<HassEntity>>,
    pub watcher: watch::Sender<()>,
}

impl CachedEntity {
    /// Created when we know the ID, but don't have the data yet.
    pub fn new(entity_id: &str) -> Self {
        let (watcher, _) = watch::channel(());
        Self {
            entity_id: entity_id.to_string(),
            state: RwLock::new(None),
            watcher,
        }
    }

    /// Created when we already have the data (Initial Population!)
    pub fn new_with_state(entity: HassEntity) -> Self {
        let (watcher, _) = watch::channel(());
        Self {
            entity_id: entity.entity_id.clone(),
            state: RwLock::new(Some(entity)),
            watcher,
        }
    }

    pub async fn apply_update(&self, new_state: HassEntity) {
        let mut write_guard = self.state.write().await;

        *write_guard = Some(new_state);

        let _ = self.watcher.send(());
    }

    /// Updates the state only if the new state has a newer last_updated timestamp.
    /// Returns true if the update was applied, false otherwise.
    pub async fn update_if_newer(&self, new_state: HassEntity) -> bool {
        let mut write_guard = self.state.write().await;

        let should_update = match &*write_guard {
            Some(current) => current.last_updated < new_state.last_updated,
            None => true,
        };

        if should_update {
            *write_guard = Some(new_state);
            let _ = self.watcher.send(());
            true
        } else {
            false
        }
    }

    pub async fn get_as<T>(&self) -> HaStateResult<DomainEntity<T>>
    where
        T: TryFromAttributes,
    {
        let read_guard = self.state.read().await;
        let entity = read_guard.as_ref().ok_or(CacheLayerError::CacheMiss)?;

        DomainEntity::from_hass_entity(entity.clone())
    }

    pub async fn get_or_fetch_as<T, F, Fut>(&self, fetcher: F) -> HaStateResult<DomainEntity<T>>
    where
        T: TryFromAttributes,
        F: FnOnce() -> Fut,
        Fut: std::future::Future<Output = HaStateResult<HassEntity>>,
    {
        if let Ok(domain_entity) = self.get_as::<T>().await {
            return Ok(domain_entity);
        }

        let mut write_guard = self.state.write().await;

        if write_guard.is_some() {
            let entity = write_guard.as_ref().unwrap();
            return DomainEntity::from_hass_entity(entity.clone());
        }

        let new_state = fetcher().await?;

        let parsed_domain_entity = DomainEntity::from_hass_entity(new_state.clone())?;

        *write_guard = Some(new_state);
        let _ = self.watcher.send(());

        Ok(parsed_domain_entity)
    }

    pub async fn get_state(&self) -> Option<HassEntity> {
        self.state.read().await.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::types::HassEntity;
    use chrono::{DateTime, Utc};

    fn mock_entity(entity_id: &str, state: &str, last_updated: DateTime<Utc>) -> HassEntity {
        HassEntity {
            entity_id: entity_id.to_string(),
            state: state.to_string(),
            attributes: serde_json::json!({}),
            last_changed: last_updated,
            last_updated,
            context: Some(crate::api::types::entity::Context {
                id: "test".to_string(),
                parent_id: None,
                user_id: None,
            }),
        }
    }

    #[tokio::test]
    async fn test_update_if_newer() {
        let now = Utc::now();
        let entity = CachedEntity::new("light.test");

        // 1. Initial update (None -> Some)
        let state1 = mock_entity("light.test", "on", now);
        assert!(entity.update_if_newer(state1.clone()).await);

        // 2. Older update (should be ignored)
        let older = now - chrono::Duration::seconds(10);
        let state2 = mock_entity("light.test", "off", older);
        assert!(!entity.update_if_newer(state2).await);
        
        // 3. Verify state remains state1
        assert_eq!(entity.get_as::<crate::state::domains::light::LightAttributes>().await.unwrap().state, "on");

        // 4. Newer update (should be applied)
        let newer = now + chrono::Duration::seconds(10);
        let state3 = mock_entity("light.test", "off", newer);
        assert!(entity.update_if_newer(state3).await);
        assert_eq!(entity.get_as::<crate::state::domains::light::LightAttributes>().await.unwrap().state, "off");
    }

    #[tokio::test]
    async fn test_get_or_fetch_as_hits_cache() {
        let now = Utc::now();
        let state = mock_entity("light.test", "on", now);
        let entity = CachedEntity::new_with_state(state);

        // Fetcher that panics if called
        let fetcher = || async {
            panic!("Fetcher should not be called when cache is hit!");
            #[allow(unreachable_code)]
            Ok(mock_entity("light.test", "off", now))
        };

        let result = entity.get_or_fetch_as::<crate::state::domains::light::LightAttributes, _, _>(fetcher).await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap().state, "on");
    }
}
