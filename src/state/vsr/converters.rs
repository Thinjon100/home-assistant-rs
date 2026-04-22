use std::any::Any;
use std::sync::Arc;
use crate::state::error::HaStateResult;

/// Handlers for converting a type-erased watch channel to/from JSON.
#[derive(Clone)]
pub(crate) struct VsrConverters {
    /// Function to get the current value as a JSON value.
    /// Takes a `&dyn Any` which is a `watch::Receiver<Option<T>>`.
    pub(crate) get_json: Arc<dyn Fn(&dyn Any) -> serde_json::Value + Send + Sync>,
    /// Function to set the value from a JSON value.
    /// Takes a `&dyn Any` which is a `watch::Sender<Option<T>>`.
    pub(crate) set_json: Arc<dyn Fn(&dyn Any, serde_json::Value) -> HaStateResult<()> + Send + Sync>,
}
