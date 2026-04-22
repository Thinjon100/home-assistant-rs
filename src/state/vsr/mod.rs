use serde::{Serialize, de::DeserializeOwned};
use std::any::{Any, type_name};
use std::collections::HashMap;
use std::fmt::Debug;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use tokio::sync::{RwLock, watch};
use tracing::{debug, error, info};

use crate::state::error::{CacheLayerError, HaStateResult};

/// Converters module.
pub(crate) mod converters;
/// Key module.
pub mod key;

use converters::VsrConverters;
pub use key::VsrKey;

/// The VirtualStateRegistry is a centralized, type-safe store for global reactive state.
///
/// It uses a "Type Erasure" pattern to store heterogeneous data types in a single map.
/// Each key maps to a `tokio::sync::watch` channel, wrapped in an `Arc<dyn Any>`.
/// This allows different parts of the system to share and react to state without
/// knowing the full set of possible types at compile time.
#[derive(Clone)]
pub struct VirtualStateRegistry {
    /// Holds the transmit half of the watch channels.
    senders: Arc<RwLock<HashMap<String, Arc<dyn Any + Send + Sync>>>>,
    /// Holds the receive half of the watch channels.
    receivers: Arc<RwLock<HashMap<String, Arc<dyn Any + Send + Sync>>>>,
    /// JSON converters captured for each registered key.
    converters: Arc<RwLock<HashMap<String, VsrConverters>>>,
    /// Global flag for high-visibility logging of all state changes.
    verbose_logging: Arc<AtomicBool>,
}

impl VirtualStateRegistry {
    /// Creates a new `VirtualStateRegistry`.
    pub fn new() -> Self {
        Self {
            senders: Arc::new(RwLock::new(HashMap::new())),
            receivers: Arc::new(RwLock::new(HashMap::new())),
            converters: Arc::new(RwLock::new(HashMap::new())),
            verbose_logging: Arc::new(AtomicBool::new(false)),
        }
    }

    /// Toggles the verbose logging mode.
    pub fn set_verbose(&self, enabled: bool) {
        self.verbose_logging.store(enabled, Ordering::Relaxed);
    }

    /// Checks if verbose logging is currently enabled.
    pub fn is_verbose(&self) -> bool {
        self.verbose_logging.load(Ordering::Relaxed)
    }

    /// Internal helper: Gets an existing channel, or creates a new one safely.
    async fn get_or_create_channel<T>(
        &self,
        key: &str,
    ) -> HaStateResult<(Arc<watch::Sender<Option<T>>>, watch::Receiver<Option<T>>)>
    where
        T: Clone + Send + Sync + Serialize + DeserializeOwned + PartialEq + 'static,
    {
        let mut receivers = self.receivers.write().await;

        if let Some(rx_any) = receivers.get(key) {
            if let Ok(rx) = rx_any.clone().downcast::<watch::Receiver<Option<T>>>() {
                let tx_any = self.senders.read().await.get(key).unwrap().clone();
                let tx = tx_any.downcast::<watch::Sender<Option<T>>>().unwrap();
                return Ok((tx, (*rx).clone()));
            } else {
                error!("Type mismatch in VirtualStateRegistry for key: {}", key);
                return Err(CacheLayerError::TypeMismatch {
                    key: key.to_string(),
                    expected: type_name::<T>().to_string(),
                });
            }
        }

        if self.is_verbose() {
            debug!(
                "[VSR CHANGE] Creating new virtual state channel for: {}",
                key
            );
        }
        let (tx, rx) = watch::channel::<Option<T>>(None);

        let tx_arc = Arc::new(tx);
        let rx_arc = Arc::new(rx.clone());

        self.senders
            .write()
            .await
            .insert(key.to_string(), tx_arc.clone());
        receivers.insert(key.to_string(), rx_arc);

        let get_json = {
            move |rx_any: &dyn Any| {
                let rx = rx_any.downcast_ref::<watch::Receiver<Option<T>>>().unwrap();
                serde_json::to_value(&*rx.borrow()).unwrap_or(serde_json::Value::Null)
            }
        };

        let key_name = key.to_string();
        let set_json = {
            let key_name = key_name.clone();
            move |tx_any: &dyn Any, json: serde_json::Value| {
                let tx = tx_any.downcast_ref::<watch::Sender<Option<T>>>().unwrap();
                let val: Option<T> = serde_json::from_value(json).map_err(|e| {
                    error!("Failed to deserialize VSR value for {}: {:?}", key_name, e);
                    CacheLayerError::TypeMismatch {
                        key: key_name.clone(),
                        expected: type_name::<T>().to_string(),
                    }
                })?;

                tx.send_if_modified(|old_val| {
                    if *old_val != val {
                        *old_val = val;
                        true
                    } else {
                        false
                    }
                });
                Ok(())
            }
        };

        self.converters.write().await.insert(
            key.to_string(),
            VsrConverters {
                get_json: Arc::new(get_json),
                set_json: Arc::new(set_json),
            },
        );

        Ok((tx_arc, rx))
    }

    /// Gets a value from the registry by typed key.
    pub async fn get<T>(&self, key: VsrKey<T>) -> HaStateResult<Option<T>>
    where
        T: Serialize + DeserializeOwned + PartialEq + Clone + Send + Sync + Debug + 'static,
    {
        self.get_raw(key.path).await
    }

    /// Gets a value from the registry by string path.
    pub async fn get_raw<T>(&self, key: &str) -> HaStateResult<Option<T>>
    where
        T: Serialize + DeserializeOwned + PartialEq + Clone + Send + Sync + 'static,
    {
        let (_, rx) = self.get_or_create_channel::<T>(key).await?;
        Ok(rx.borrow().clone())
    }

    /// Sets a value in the registry by typed key.
    pub async fn set<T>(&self, key: VsrKey<T>, value: T) -> HaStateResult<()>
    where
        T: Serialize + DeserializeOwned + PartialEq + Clone + Send + Sync + Debug + 'static,
    {
        self.set_raw(key.path, value).await
    }

    /// Sets a value in the registry by string path, wrapping the value in an Option.
    pub async fn set_raw<T>(&self, key: &str, value: T) -> HaStateResult<()>
    where
        T: Serialize + DeserializeOwned + PartialEq + Clone + Send + Sync + Debug + 'static,
    {
        self.set_opt_raw(key, Some(value)).await
    }

    /// Sets an optional value in the registry by typed key
    pub async fn set_opt<T>(&self, key: VsrKey<T>, value: Option<T>) -> HaStateResult<()>
    where
        T: Serialize + DeserializeOwned + PartialEq + Clone + Send + Sync + Debug + 'static,
    {
        self.set_opt_raw(key.path, value).await
    }

    /// Sets an optional value in the registry by string path
    pub async fn set_opt_raw<T>(&self, key: &str, value: Option<T>) -> HaStateResult<()>
    where
        T: Serialize + DeserializeOwned + PartialEq + Clone + Send + Sync + Debug + 'static,
    {
        if self.is_verbose() {
            info!("[VSR CHANGE] {} -> {:?}", key, value);
        }
        let (tx, _) = self.get_or_create_channel::<T>(key).await?;

        tx.send_if_modified(|old_val| {
            if *old_val != value {
                *old_val = value;
                true
            } else {
                false
            }
        });

        Ok(())
    }

    /// Binds a stream to a typed key, automatically updating the registry when the stream emits new values.
    pub async fn bind<S, T>(&self, key: VsrKey<T>, stream: S) -> HaStateResult<()>
    where
        S: futures::Stream<Item = T> + Send + 'static,
        T: Serialize + DeserializeOwned + PartialEq + Clone + Send + Sync + Debug + 'static,
    {
        self.bind_raw(key.path, stream).await
    }

    /// Binds a stream to a string path, automatically updating the registry when the stream emits new values.
    pub async fn bind_raw<S, T>(&self, key: &str, stream: S) -> HaStateResult<()>
    where
        S: futures::Stream<Item = T> + Send + 'static,
        T: Serialize + DeserializeOwned + PartialEq + Clone + Send + Sync + Debug + 'static,
    {
        let (tx, _) = self.get_or_create_channel::<T>(key).await?;
        let key_name = key.to_string();
        let vsr_clone = self.clone();

        tokio::spawn(async move {
            use futures::StreamExt;
            tokio::pin!(stream);
            if vsr_clone.is_verbose() {
                debug!(
                    "[VSR CHANGE] Starting detached VSR binding for: {}",
                    key_name
                );
            }
            while let Some(new_val) = stream.next().await {
                if vsr_clone.is_verbose() {
                    info!("[VSR CHANGE] {} -> {:?}", key_name, new_val);
                }
                tx.send_if_modified(|old_val| {
                    let wrapped_val = Some(new_val.clone());
                    if *old_val != wrapped_val {
                        *old_val = wrapped_val;
                        true
                    } else {
                        false
                    }
                });
            }
            if vsr_clone.is_verbose() {
                debug!("[VSR CHANGE] VSR binding stream for '{}' closed.", key_name);
            }
        });

        Ok(())
    }

    /// Watches a typed key for changes, returning a stream of updated values.
    pub async fn watcher<T>(
        &self,
        key: VsrKey<T>,
    ) -> HaStateResult<impl futures::Stream<Item = T> + Send + 'static>
    where
        T: Serialize + DeserializeOwned + PartialEq + Clone + Send + Sync + Debug + 'static,
    {
        self.watcher_raw(key.path).await
    }

    /// Watches a string path for changes, returning a stream of updated values.
    pub async fn watcher_raw<T>(
        &self,
        key: &str,
    ) -> HaStateResult<impl futures::Stream<Item = T> + Send + 'static>
    where
        T: Serialize + DeserializeOwned + PartialEq + Clone + Send + Sync + Debug + 'static,
    {
        let (_, mut rx) = self.get_or_create_channel::<T>(key).await?;

        Ok(async_stream::stream! {
            let initial = rx.borrow_and_update().clone();
            if let Some(val) = initial {
                yield val;
            }

            while rx.changed().await.is_ok() {
                let new_val = rx.borrow_and_update().clone();
                if let Some(val) = new_val {
                    yield val;
                }
            }
        })
    }

    /// Returns a list of all keys in the registry.
    pub async fn get_all_keys(&self) -> Vec<String> {
        self.receivers.read().await.keys().cloned().collect()
    }

    /// Gets a value from the registry as JSON.
    pub async fn get_as_json(&self, key: &str) -> HaStateResult<serde_json::Value> {
        let receivers = self.receivers.read().await;
        let converters = self.converters.read().await;

        if let (Some(rx_any), Some(conv)) = (receivers.get(key), converters.get(key)) {
            Ok((conv.get_json)(&**rx_any))
        } else {
            Err(CacheLayerError::TypeMismatch {
                key: key.to_string(),
                expected: "Registered VSR Key".to_string(),
            })
        }
    }

    /// Sets a value in the registry from JSON.
    pub async fn set_from_json(&self, key: &str, value: serde_json::Value) -> HaStateResult<()> {
        let senders = self.senders.read().await;
        let converters = self.converters.read().await;

        if let (Some(tx_any), Some(conv)) = (senders.get(key), converters.get(key)) {
            (conv.set_json)(&**tx_any, value)
        } else {
            Err(CacheLayerError::TypeMismatch {
                key: key.to_string(),
                expected: "Registered VSR Key".to_string(),
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use futures::StreamExt;

    #[tokio::test]
    async fn test_vsr_type_safety() {
        let vsr = VirtualStateRegistry::new();
        let temp_key = VsrKey::<i32>::new("temp");

        vsr.set(temp_key.clone(), 25).await.unwrap();

        let result = vsr.watcher_raw::<f64>("temp").await;
        assert!(matches!(result, Err(CacheLayerError::TypeMismatch { .. })));

        let watcher = vsr.watcher(temp_key).await.unwrap();
        tokio::pin!(watcher);
        assert_eq!(watcher.next().await.unwrap(), 25);
    }

    #[tokio::test]
    async fn test_vsr_bind_stream() {
        let vsr = VirtualStateRegistry::new();
        let stream_key = VsrKey::<i32>::new("stream_key");
        let (tx, mut rx) = tokio::sync::mpsc::channel(10);

        let stream = async_stream::stream! {
            while let Some(v) = rx.recv().await {
                yield v;
            }
        };

        vsr.bind(stream_key.clone(), stream).await.unwrap();

        let watcher = vsr.watcher(stream_key).await.unwrap();
        tokio::pin!(watcher);

        tx.send(42).await.unwrap();
        assert_eq!(watcher.next().await.unwrap(), 42);

        tx.send(43).await.unwrap();
        assert_eq!(watcher.next().await.unwrap(), 43);
    }

    #[tokio::test]
    async fn test_vsr_json_converters() {
        let vsr = VirtualStateRegistry::new();
        let int_key = VsrKey::<i32>::new("int_val");
        let bool_key = VsrKey::<bool>::new("bool_val");

        vsr.set(int_key, 42).await.unwrap();
        vsr.set(bool_key, true).await.unwrap();

        let int_json = vsr.get_as_json("int_val").await.unwrap();
        assert_eq!(int_json, serde_json::json!(42));

        let bool_json = vsr.get_as_json("bool_val").await.unwrap();
        assert_eq!(bool_json, serde_json::json!(true));

        vsr.set_from_json("int_val", serde_json::json!(100))
            .await
            .unwrap();
        assert_eq!(vsr.get_raw::<i32>("int_val").await.unwrap(), Some(100));

        vsr.set_from_json("bool_val", serde_json::json!(false))
            .await
            .unwrap();
        assert_eq!(vsr.get_raw::<bool>("bool_val").await.unwrap(), Some(false));

        let result = vsr
            .set_from_json("int_val", serde_json::json!("not an int"))
            .await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_vsr_set_opt_silences_watcher() {
        let vsr = VirtualStateRegistry::new();
        let key = VsrKey::<i32>::new("opt_test");

        vsr.set(key.clone(), 42).await.unwrap();

        let watcher = vsr.watcher(key.clone()).await.unwrap();
        tokio::pin!(watcher);

        assert_eq!(watcher.next().await.unwrap(), 42);

        vsr.set_opt(key.clone(), None).await.unwrap();

        assert_eq!(vsr.get(key.clone()).await.unwrap(), None);

        vsr.set(key.clone(), 100).await.unwrap();
        assert_eq!(watcher.next().await.unwrap(), 100);
    }
}
