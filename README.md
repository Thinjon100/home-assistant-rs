# home-assistant-rs

`home-assistant-rs` is a resilient, asynchronous Rust library designed to act as a high-performance WebSocket client for the Home Assistant API.

## Core philosophy
This library is designed to be a robust foundation for Home Assistant automations. It handles the complexities of WebSocket management, authentication, and state caching, allowing you to focus on your automation logic.

- **Resilient**: Automatic reconnection with backoff.
- **Type-Safe**: Uses strongly-typed messages and a type-safe Virtual State Registry (VSR).
- **Asynchronous**: Built on `tokio` for high concurrency.
- **Decoupled**: Minimal assumptions about your environment; uses traits for telemetry and logging.

## Tech Stack & Core Dependencies

*   **Async Runtime:** [`tokio`](https://tokio.rs/)
*   **WebSockets:** [`tokio-tungstenite`](https://docs.rs/tokio-tungstenite/latest/tokio_tungstenite/)
*   **Serialization:** [`serde`](https://serde.rs/) and `serde_json`
*   **Error Handling:** [`thiserror`](https://docs.rs/thiserror/latest/thiserror/)

## Quick Start

Add this to your `Cargo.toml`:

```toml
[dependencies]
home-assistant-rs = "0.1.0"
tokio = { version = "1", features = ["full"] }
```

### Basic Example

```rust
use home_assistant_rs::{HaConfig, HaWsClient};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = HaConfig::new_basic(
        "http://localhost:8123".to_string(),
        "YOUR_LONG_LIVED_ACCESS_TOKEN".to_string(),
    )?;

    let api = HaApi::connect(&config).await?;
    
    println!("Connected to Home Assistant!");

    // Get the state of a light
    use home_assistant_rs::api::api::HaApiProvider;
    if let Ok(state) = api.get_state("light.living_room").await {
        println!("Living room light is: {}", state.state);
    }

    Ok(())
}
```

## Features

- **Virtual State Registry (VSR)**: A type-erased, reactive store for global state.
- **Service Router**: Cleanly dispatch service calls to Home Assistant.
- **Smart Home Cache**: Maintains an in-memory mirror of your Home Assistant state.
- **Telemetry Trait**: Inject your own telemetry/logging implementation (e.g., InfluxDB, Prometheus).

## Configuration

Configuration should be handled via `HaConfig`. It's recommended to use environment variables (e.g., via `dotenvy`) for sensitive information like access tokens.

## License

Licensed under the MIT License.
