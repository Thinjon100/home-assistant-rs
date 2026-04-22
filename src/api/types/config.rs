use serde::{Deserialize, Serialize};
use std::fmt;

/// This object represents the Home Assistant Config
///
/// This will get a dump of the current config in Home Assistant.
/// [Fetch Config](https://developers.home-assistant.io/docs/api/websocket/#fetching-config)
/// Represents the Home Assistant server configuration.
///
/// This provides details about the server's location, version, and active components.
/// See the [Home Assistant documentation](https://developers.home-assistant.io/docs/api/websocket/#fetching-config) for more details.
#[derive(Debug, Serialize, Deserialize, PartialEq)]
pub struct HassConfig {
    /// The latitude of the Home Assistant instance.
    pub latitude: f32,
    /// The longitude of the Home Assistant instance.
    pub longitude: f32,
    /// The elevation of the Home Assistant instance in meters.
    pub elevation: u32,
    /// The unit system used by the Home Assistant instance (metric or imperial).
    pub unit_system: UnitSystem,
    /// The name of the location (e.g., "Home").
    pub location_name: String,
    /// The time zone of the Home Assistant instance (e.g., "America/New_York").
    pub time_zone: String,
    /// A list of active components/integrations.
    pub components: Vec<String>,
    /// The directory where the configuration is stored.
    pub config_dir: String,
    /// A list of directories whitelisted for external file access.
    pub whitelist_external_dirs: Vec<String>,
    /// The version of the Home Assistant instance.
    pub version: String,
    /// The source of the configuration.
    pub config_source: String,
    /// Whether the server is running in safe mode.
    pub safe_mode: bool,
    /// The external URL of the Home Assistant instance, if configured.
    pub external_url: Option<String>,
    /// The internal URL of the Home Assistant instance, if configured.
    pub internal_url: Option<String>,
}

/// This is part of HassConfig
/// Represents the unit system used by Home Assistant.
#[derive(Debug, Serialize, Deserialize, PartialEq)]
pub struct UnitSystem {
    /// Unit of length (e.g., "km" or "mi").
    pub length: String,
    /// Unit of mass (e.g., "kg" or "lb").
    pub mass: String,
    /// Unit of pressure (e.g., "Pa" or "psi").
    pub pressure: String,
    /// Unit of temperature (e.g., "°C" or "°F").
    pub temperature: String,
    /// Unit of volume (e.g., "L" or "gal").
    pub volume: String,
}

impl fmt::Display for HassConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "HassConfig {{\n")?;
        write!(f, "  latitude: {},\n", self.latitude)?;
        write!(f, "  longitude: {},\n", self.longitude)?;
        write!(f, "  elevation: {},\n", self.elevation)?;
        write!(f, "  unit_system: {:?},\n", self.unit_system)?;
        write!(f, "  location_name: {},\n", self.location_name)?;
        write!(f, "  time_zone: {},\n", self.time_zone)?;
        write!(f, "  components: {:?},\n", self.components)?;
        write!(f, "  config_dir: {},\n", self.config_dir)?;
        write!(
            f,
            "  whitelist_external_dirs: {:?},\n",
            self.whitelist_external_dirs
        )?;
        write!(f, "  version: {},\n", self.version)?;
        write!(f, "  config_source: {},\n", self.config_source)?;
        write!(f, "  safe_mode: {},\n", self.safe_mode)?;
        write!(f, "  external_url: {:?},\n", self.external_url)?;
        write!(f, "  internal_url: {:?},\n", self.internal_url)?;
        write!(f, "}}")?;
        Ok(())
    }
}

impl fmt::Display for UnitSystem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "UnitSystem {{\n")?;
        write!(f, "  length: {},\n", self.length)?;
        write!(f, "  mass: {},\n", self.mass)?;
        write!(f, "  pressure: {},\n", self.pressure)?;
        write!(f, "  temperature: {},\n", self.temperature)?;
        write!(f, "  volume: {},\n", self.volume)?;
        write!(f, "}}")?;
        Ok(())
    }
}
