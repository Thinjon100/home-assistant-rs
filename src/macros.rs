// --- Debug Helpers ---
// These macros assist in implementing core::fmt::Debug for domain attributes.

/// Appends an `Option<T>` field to a Debug struct builder only if it contains a value.
macro_rules! debug_option {
    ($builder:expr, $source:expr, $field:ident) => {
        if let Some(ref val) = $source.$field {
            $builder.field(stringify!($field), val);
        }
    };
}

/// Appends a `Vec<T>` field to a Debug struct builder only if it is not empty.
macro_rules! debug_vec {
    ($builder:expr, $source:expr, $field:ident) => {
        if !$source.$field.is_empty() {
            $builder.field(stringify!($field), &$source.$field);
        }
    };
}

// --- Attribute Parsing Helpers ---
// These macros assist in parsing the raw JSON attributes from Home Assistant.

/// Extracts a string field from JSON attributes and converts it to a `String`.
macro_rules! parse_string {
    ($attributes:expr, $field:ident) => {
        $attributes
            .get(stringify!($field))
            .and_then(|v| v.as_str())
            .map(|s| s.to_string())
    };
}

/// Extracts a string field from JSON attributes and converts it to an Enum using `From<&str>`.
macro_rules! parse_enum {
    ($attributes:expr, $field:ident) => {
        $attributes
            .get(stringify!($field))
            .and_then(|v| v.as_str())
            .map(From::from)
    };
}

/// Extracts a `u64` field from JSON attributes and casts it to a specific numeric type.
macro_rules! parse_u64_as {
    ($attributes:expr, $field:ident, $type:ty) => {
        $attributes
            .get(stringify!($field))
            .and_then(|v| v.as_u64())
            .map(|v| v as $type)
    };
}

/// Extracts an `f64` field from JSON attributes.
macro_rules! parse_f64 {
    ($attributes:expr, $field:ident) => {
        $attributes.get(stringify!($field)).and_then(|v| v.as_f64())
    };
}

/// Extracts an ISO 8601 string from JSON attributes and parses it as a UTC DateTime.
macro_rules! parse_datetime {
    ($attributes:expr, $field:ident) => {
        $attributes
            .get(stringify!($field))
            .and_then(|v| v.as_str())
            .and_then(|s| {
                s.parse::<$crate::chrono::DateTime<$crate::chrono::Utc>>()
                    .ok()
            })
    };
}

/// Extracts an array of strings from JSON attributes and converts it to a `Vec<String>`.
macro_rules! parse_string_vec {
    ($attributes:expr, $field:ident) => {
        $attributes
            .get(stringify!($field))
            .and_then(|v| v.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|v| v.as_str().map(|s| s.to_string()))
                    .collect::<Vec<String>>()
            })
            .unwrap_or_default()
    };
}

/// Extracts an array of strings from JSON attributes and converts it to a `Vec<Enum>` using `From<&str>`.
macro_rules! parse_enum_vec {
    ($attributes:expr, $field:ident) => {
        $attributes
            .get(stringify!($field))
            .and_then(|v| v.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|v| v.as_str().map(From::from))
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default()
    };
}

/// The `computed!` macro creates a reactive stream by combining multiple input streams.
///
/// ### Synchronization Logic (The "All-Join" Semantic)
/// Unlike a standard "Merge", this macro implements a join-like behavior:
/// 1. It keeps track of the latest value from every input stream in a local `Option`.
/// 2. It only executes the provided closure and yields a result once **every** input stream
///    has yielded at least one value.
/// 3. Subsequent updates from *any* single input will trigger a new calculation using the
///    cached "latest" values of the others.
///
/// ### Name Shadowing & Pinning
/// To keep the DSL clean, the macro shadows the input names:
/// - Outside the loop, we use `tokio::pin!` to ensure the streams stay put in memory.
/// - Inside the closure, we re-bind the names (e.g., `let temp = temp;`) to unwrap the
///   internal `Option`s and present a clean API to the user.
#[macro_export]
macro_rules! computed {
    ($($watcher:ident),+ => |$($val:ident),+| $body:expr) => {
        $crate::async_stream::stream! {
            // 1. Initialize local state for the latest values
            $( let mut $val = None; )+

            // 2. Move watchers in and pin them
            // We use tokio::pin! inside the stream! block.
            // This works because the generator state itself is pinned when polled.
            $(
                let mut $watcher = $watcher;
                $crate::tokio::pin!($watcher);
            )+

            loop {
                $crate::tokio::select! {
                    $(
                        res = $crate::futures::StreamExt::next(&mut $watcher) => {
                            match res {
                                Some(new_val) => $val = Some(new_val),
                                None => break, // One of the streams closed
                            }
                        }
                    )+
                }

                // If all streams have yielded at least one value
                if let ($( &Some(ref $val), )+) = ( $( &$val, )+ ) {
                    // Re-bind names for the body (unwrapping the Options)
                    let result = {
                        $( let $val = $val; )+
                        $body
                    };

                    if let Some(r) = result {
                        yield r;
                    }
                }
            }
        }
    };
}

/// Defines a services struct for a Home Assistant domain.
///
/// This macro generates:
/// 1. A struct with a `handler` field.
/// 2. A `new` constructor.
/// 3. An internal `domain()` helper method.
#[macro_export]
macro_rules! define_services {
    (
        $(#[$meta:meta])*
        $name:ident, $domain:expr
    ) => {
        $(#[$meta])*
        pub struct $name {
            handler: std::sync::Arc<dyn $crate::state::service_router::ServiceCallHandler>,
        }

        impl $name {
            /// Creates a new instance of the services struct.
            ///
            /// # Arguments
            ///
            /// * `handler` - The service call handler to use.
            pub(crate) fn new(handler: std::sync::Arc<dyn $crate::state::service_router::ServiceCallHandler>) -> Self {
                Self { handler }
            }

            /// Returns the domain string for this service group.
            fn domain(&self) -> &'static str {
                $domain
            }
        }
    };
}

// Re-export them so they are available in other modules (if not using #[macro_use])
// pub(crate) use debug_option;
// pub(crate) use debug_vec;
// pub(crate) use parse_string;
// pub(crate) use parse_enum;
// pub(crate) use parse_u64_as;
// pub(crate) use parse_f64;
// pub(crate) use parse_string_vec;
// pub(crate) use parse_enum_vec;
