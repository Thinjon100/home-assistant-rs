use home_assistant_rs::{HaApi, HaConfig};
use std::env;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize logging
    tracing_subscriber::fmt::init();

    // Try to get config from environment variables
    let url =
        env::var("HA_URL").unwrap_or_else(|_| "ws://localhost:8123/api/websocket".to_string());
    let token = env::var("HA_TOKEN").expect("HA_TOKEN environment variable is required");

    println!("Connecting to {}...", url);

    let config = HaConfig::new_basic(url, token)?;

    // The high-level HaApi::connect handles spawning the engine and waiting for auth
    let api = HaApi::connect(&config).await?;
    println!("Connected to Home Assistant!");

    // Example: Fetch all states
    use home_assistant_rs::api::api::HaApiProvider;
    let states = api.get_states().await?;
    println!("Fetched {} entities from Home Assistant", states.len());

    // Example: Get state of a specific entity
    if let Some(entity_id) = states.first().map(|e| &e.entity_id) {
        let state = api.get_state(entity_id).await?;
        println!("State of {}: {}", entity_id, state.state);
    }

    Ok(())
}
