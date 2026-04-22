/// Macro to define bitflags for domain features and generate helper methods for Attributes.
///
/// This macro is the primary way to define "Supported Features" for Home Assistant domains.
/// It automates the boilerplate of creating bitwise flags and providing clean, discoverable
/// methods for checking those flags on an entity's attributes.
///
/// # What it generates:
/// 1. **A `bitflags!` struct**: Named after `$name`, implementing full bitwise logic and Serde support.
/// 2. **A `from_json` method**: On the generated struct, which handles the manual parsing of the
///    `supported_features` field from a raw JSON map.
/// 3. **Helper methods**: On the `$attr_struct` for every variant, providing high-level `supports_...`
///    checks that link back to the feature definitions.
/// 4. **A generic `supports` method**: On the `$attr_struct` that accepts the `$name` struct, allowing
///    for dynamic or multi-flag checks.
///
/// # Arguments:
/// * `$name` - The name of the bitflags struct to create (e.g., `FanEntityFeature`).
/// * `$attr_struct` - The name of the attributes struct to "attach" methods to (e.g., `FanAttributes`).
/// * `$doc` - Documentation for the specific feature (becomes the doc for both the flag and the helper).
/// * `$variant` - The constant name (e.g., `SET_SPEED`).
/// * `$value` - The bitmask integer (e.g., `1`, `2`, `4`).
/// * `$fn_name` - The method name to generate (e.g., `supports_set_speed`).
///
/// # Example:
/// ```rust,ignore
/// define_features!(FanEntityFeature, FanAttributes, {
///     /// Fan speed can be set via percentage.
///     SET_SPEED = 1 => supports_set_speed,
///     /// Fan can oscillate (move side to side).
///     OSCILLATE = 2 => supports_oscillate,
/// });
/// ```
#[macro_export]
macro_rules! define_features {
    ($name:ident, $attr_struct:ident, {
        $(
            #[doc = $doc:expr]
            $variant:ident = $value:expr => $fn_name:ident
        ),* $(,)?
    }) => {
        bitflags::bitflags! {
            /// Bit flags representing the supported features of the entity.
            #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
            #[serde(transparent)]
            pub struct $name: u32 {
                $(
                    #[doc = concat!($doc, " (Bitwise value: ", stringify!($value), ")")]
                    const $variant = $value;
                )*
            }
        }

        impl $name {
            /// Parses the bitflags from a Home Assistant attributes JSON object.
            pub fn from_json(attributes: &serde_json::Value) -> Self {
                let bits = attributes.get("supported_features")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(0) as u32;
                Self::from_bits_retain(bits)
            }
        }

        impl $attr_struct {
            #[doc = concat!("Checks if the entity supports a specific [", stringify!($name), "] or combination of features.")]
            ///
            /// This allows for dynamic checks or checking multiple features at once using
            /// bitwise operators (e.g., `attr.supports(Feature::A | Feature::B)`).
            pub fn supports(&self, feature: $name) -> bool {
                self.supported_features.contains(feature)
            }

            $(
                #[doc = concat!("Returns whether the entity supports [", stringify!($name), "::", stringify!($variant), "].")]
                ///
                /// # Returns
                ///
                /// `true` if supported, `false` otherwise.
                pub fn $fn_name(&self) -> bool {
                    self.supported_features.contains($name::$variant)
                }
            )*
        }
    };
}
