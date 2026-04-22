use serde::{Serialize, de::DeserializeOwned};
use std::marker::PhantomData;

/// A type-safe handle to a Virtual State Registry variable.
///
/// This struct carries both the string path of the variable and its expected type
/// at compile time, eliminating typos and type mismatches at the call site.
pub struct VsrKey<T: Serialize + DeserializeOwned> {
    /// Path.
    pub path: &'static str,
    /// Marker.
    _marker: PhantomData<T>,
}

impl<T: Serialize + DeserializeOwned> Clone for VsrKey<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T: Serialize + DeserializeOwned> Copy for VsrKey<T> {}

impl<T: Serialize + DeserializeOwned> VsrKey<T> {
    /// Creates a new `VsrKey`.
    pub const fn new(path: &'static str) -> Self {
        Self {
            path,
            _marker: PhantomData,
        }
    }
}
