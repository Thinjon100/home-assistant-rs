use async_stream::stream;
use futures::stream::Stream;
use std::marker::PhantomData;
use std::sync::Arc;
use tokio::sync::watch;

use crate::state::cached_entity::CachedEntity;
use crate::state::domains::domain::{DomainEntity, TryFromAttributes};
use crate::state::error::CacheLayerError;
use crate::state::error::HaStateResult;

/// Watches for changes to a specific entity and yields the entity when it changes.
pub struct EntityWatcher<T> {
    /// The entity to watch.
    container: Arc<CachedEntity>,
    /// The receiver for the change watcher.
    rx: watch::Receiver<()>,
    /// Whether the initial value has been yielded.
    yielded_initial: bool,
    /// The type of entity to watch.
    _phantom: PhantomData<T>,
}

impl<T> EntityWatcher<T>
where
    T: TryFromAttributes,
{
    /// Creates a new `EntityWatcher` that watches for changes to a specific entity.
    pub fn new(container: Arc<CachedEntity>, rx: watch::Receiver<()>) -> Self {
        Self {
            container,
            rx,
            yielded_initial: false,
            _phantom: PhantomData,
        }
    }

    /// Receives the next value from the watcher.
    /// If the initial value has not been yielded, it will be yielded immediately.
    /// Otherwise, the watcher will wait for a change to the entity state before yielding.
    ///
    /// # Errors
    /// Returns an error if the cache channel is closed or if the entity state cannot be parsed as the specified type.
    pub async fn recv(&mut self) -> HaStateResult<DomainEntity<T>> {
        // Try to yield the initial value instantly from memory
        if !self.yielded_initial {
            if let Ok(entity) = self.container.get_as::<T>().await {
                self.yielded_initial = true;
                return Ok(entity);
            }
        }

        // The Waiting Loop
        loop {
            // Await the change watcher
            if self.rx.changed().await.is_err() {
                return Err(CacheLayerError::ParseFailed(
                    "Cache channel closed".to_string(),
                ));
            }

            // A change occurred, try to yield the updated value
            match self.container.get_as::<T>().await {
                Ok(entity) => {
                    self.yielded_initial = true;
                    return Ok(entity);
                }
                Err(CacheLayerError::CacheMiss) => {
                    // The cache pinged, but it's somehow empty?
                    // Just quietly wait for the next ping.
                    continue;
                }
                Err(e) => {
                    // A real error (e.g., someone asked for a LightEntity but the ID is a climate sensor)
                    // We surface this so the automation knows its types are mismatched.
                    return Err(e);
                }
            }
        }
    }

    /// Converts the watcher into a stream that yields the entity when it changes.
    pub fn into_stream(mut self) -> impl Stream<Item = DomainEntity<T>> {
        stream! {
            loop {
                match self.recv().await {
                    Ok(val) => yield val,
                    Err(CacheLayerError::ParseFailed(msg)) if msg == "Cache channel closed" => {
                        // The core system is actually shutting down (sender dropped)
                        tracing::debug!("Cache channel closed for watcher. Ending stream.");
                        break;
                    }
                    Err(e) => {
                        // This catches WrongDomain, TypeMismatch, InvalidState, etc.
                        // If someone changes the entity type in HA, or sends bad JSON, we log it.
                        // Because `recv()` blocks on `changed().await`, continuing here is completely
                        // safe and will just wait for HA to send a corrected state update!
                        tracing::error!("Watcher encountered an error: {}. Waiting for next update...", e);
                        continue;
                    }
                }
            }
        }
    }
}

impl<T> Clone for EntityWatcher<T> {
    fn clone(&self) -> Self {
        Self {
            container: self.container.clone(), // Arc::clone under the hood
            rx: self.rx.clone(),               // Cheap tokio receiver clone
            yielded_initial: self.yielded_initial,
            _phantom: PhantomData,
        }
    }
}
