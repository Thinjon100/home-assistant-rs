use home_assistant_rs::state::domains::climate::{ClimateAttributes, HvacAction, HvacMode};
use home_assistant_rs::state::domains::domain::TryFromAttributes;
use home_assistant_rs::state::domains::light::{ColorMode, LightAttributes};
use serde_json::json;

#[test]
fn test_light_attribute_parsing() {
    let json = json!({
        "friendly_name": "Living Room Light",
        "supported_features": 20,
        "color_mode": "hs",
        "brightness": 255,
        "hs_color": [120.0, 50.0],
        "rgb_color": [255, 0, 0],
        "supported_color_modes": ["onoff", "hs", "brightness"]
    });

    let attr = LightAttributes::try_from_value(&json).unwrap();

    assert_eq!(attr.friendly_name.unwrap(), "Living Room Light");
    assert_eq!(attr.color_mode.unwrap(), ColorMode::Hs);
    assert_eq!(attr.brightness.unwrap(), 255);
    assert_eq!(attr.hs_color.unwrap(), (120.0, 50.0));
    assert_eq!(attr.rgb_color.unwrap(), (255, 0, 0));
    assert_eq!(
        attr.supported_color_modes,
        vec![ColorMode::OnOff, ColorMode::Hs, ColorMode::Brightness]
    );
}

#[test]
fn test_climate_attribute_parsing() {
    let json = json!({
        "friendly_name": "Thermostat",
        "hvac_mode": "heat",
        "hvac_action": "heating",
        "current_temperature": 18.5,
        "temperature": 21.0,
        "hvac_modes": ["heat", "off"]
    });

    let attr = ClimateAttributes::try_from_value(&json).unwrap();

    assert_eq!(attr.friendly_name.unwrap(), "Thermostat");
    assert_eq!(attr.hvac_mode.unwrap(), HvacMode::Heat);
    assert_eq!(attr.hvac_action.unwrap(), HvacAction::Heating);
    assert_eq!(attr.current_temperature.unwrap(), 18.5);
    assert_eq!(attr.target_temperature.unwrap(), 21.0);
    assert_eq!(attr.hvac_modes, vec![HvacMode::Heat, HvacMode::Off]);
}
