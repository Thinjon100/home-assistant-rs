# Guide: Implementing a New Domain

This guide explains how to add support for a new Home Assistant domain (e.g., `vacuum`, `media_player`, `cover`) to this library.

## 1. Researching the Domain

Before coding, you must understand the "ground truth" definition of the domain in Home Assistant.

### Official Source Reference
All built-in domains are located in the [Home Assistant Core Repository](https://github.com/home-assistant/core/tree/dev/homeassistant/components).

- **Domain Directory**: `homeassistant/components/{domain_name}/`
- **Service Definitions**: Check `services.yaml` in the domain directory. This defines the arguments and validation rules for every service call.
- **Attributes & Constants**: Check `const.py` or `__init__.py` for supported features and attribute keys.

---

## 2. Implementation Pattern

Every domain module in `src/state/domains/` follows a standardized pattern.

### A. Attributes Struct
Define the attributes provided by the entity. Use `Option<T>` for any field that might not be present.

```rust
#[derive(Clone)]
pub struct MyDomainAttributes {
    pub friendly_name: Option<String>,
    pub battery_level: Option<f64>,
    // ... other fields
}
```

### B. Feature Flags (Optional)
If the domain uses bitwise feature flags (like Light or Climate), use the `define_features!` macro.

```rust
define_features!(MyDomainFeature, MyDomainAttributes, {
    /// Entity supports a specific feature.
    MY_FEATURE = 1 => supports_my_feature,
});
```

### C. `TryFromAttributes` Implementation
This is the "meat" of the domain. It handles parsing the raw JSON from Home Assistant into your typed struct.

```rust
impl TryFromAttributes for MyDomainAttributes {
    const EXPECTED_DOMAIN: &'static str = "my_domain";
    type State = String; // Or a custom enum

    fn try_from_state(state: &str) -> HaStateResult<Self::State> {
        Ok(state.to_string())
    }

    fn try_from_value(attributes: &Value) -> HaStateResult<Self> {
        let friendly_name = parse_string!(attributes, friendly_name);
        let battery_level = parse_f64!(attributes, battery_level);

        Ok(Self {
            friendly_name,
            battery_level,
        })
    }
}
```

### D. `Debug` Implementation
We use a custom `Debug` implementation to avoid cluttering logs with `None` values.

```rust
impl fmt::Debug for MyDomainAttributes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut builder = f.debug_struct("MyDomainAttributes");
        debug_option!(builder, self, friendly_name);
        debug_option!(builder, self, battery_level);
        builder.finish()
    }
}
```

### E. Service Calls
Implement the async methods that interact with Home Assistant. Use the `define_services!` macro to generate the struct and boilerplate.

```rust
define_services!(
    /// Service calls for my domain entities.
    MyDomainServices, 
    "my_domain"
);

impl MyDomainServices {
    #[named]
    pub async fn my_service(&self, target: impl Into<HaServiceTarget>, value: &str) -> HaStateResult<()> {
        let data = json!({ "value": value });
        self.handler.call_service(self.domain(), function_name!(), Some(data), Some(target.into().into_json())).await?;
        Ok(())
    }
}
```

---

## 3. Registering the Domain

1.  **Add to `mod.rs`**: Add `pub mod my_domain;` and `pub use my_domain::*;` to `src/state/domains/mod.rs`.
2.  **Add to `ServiceRouter`**: Open `src/state/service_router.rs` and add your domain to the `register_services!` macro.

```rust
register_services! {
    // ... existing domains
    my_domain => MyDomainServices,
}
```

This will automatically:
- Add a field to the internal services container.
- Initialize the services in the constructor.
- Create a public `my_domain()` method on the `ServiceRouter` with professional documentation.

---

## 4. Testing the Domain

To ensure your domain parsing logic is correct and resilient, use the `DomainTestHarness` provided in `crate::test_utils`. This allows you to verify states, attributes, and full entity conversions with minimal boilerplate.

### Test Requirements
For your attributes to work with the harness, they must implement:
- `PartialEq`
- `fmt::Debug`
- `Default` (Recommended for simplified test data)

### Example Test Module
Add this to the bottom of your domain file:

```rust
#[cfg(all(test, feature = "test-util"))]
mod tests {
    use super::*;
    use crate::test_utils::DomainTestHarness;
    use serde_json::json;

    #[test]
    fn test_my_domain() {
        DomainTestHarness::<MyDomainAttributes>::new()
            // 1. Verify state mapping
            .test_state("on", "on".to_string())
            
            // 2. Verify attribute parsing
            .test_attributes(
                json!({ "friendly_name": "Test Device", "battery_level": 85 }),
                MyDomainAttributes {
                    friendly_name: Some("Test Device".to_string()),
                    battery_level: Some(85.0),
                    ..Default::default()
                }
            )
            
            // 3. Verify full entity integration
            .test_full_entity("my_domain.test_1", "on", json!({}))
            
            // 4. Verify domain guarding (should reject wrong prefixes)
            .test_wrong_domain("light.kitchen");
    }
}
```

