use std::collections::HashMap;
use std::fmt;

use serde::{Deserialize, Serialize};

/// A map of panel names to their configurations.
pub type HassPanels = HashMap<String, HassPanel>;

/// Represents a panel in the Home Assistant frontend.
#[derive(Debug, Serialize, Deserialize, PartialEq)]
pub struct HassPanel {
    /// The component used to render the panel.
    pub component_name: String,
    /// Configuration for the panel.
    pub config: Option<HassPanelConfig>,
    /// Icon associated with the panel.
    pub icon: Option<String>,
    /// Whether administrative privileges are required to view the panel.
    pub require_admin: bool,
    /// The title of the panel.
    pub title: Option<String>,
    /// The URL path where the panel is accessible.
    pub url_path: String,
}

/// Configuration details for a Home Assistant panel.
#[derive(Debug, Serialize, Deserialize, PartialEq)]
pub struct HassPanelConfig {
    /// Configuration for custom panels.
    #[serde(rename = "_panel_custom")]
    pub custom_panel: Option<HassCustomPanelConfig>,
    /// The display mode of the panel.
    pub mode: Option<String>,
    /// The title displayed in the config.
    pub title: Option<String>,
}

/// Configuration for a custom-built panel.
#[derive(Debug, Serialize, Deserialize, PartialEq)]
pub struct HassCustomPanelConfig {
    /// Whether the panel should be embedded in an iframe.
    pub embed_iframe: bool,
    /// The URL to the module defining the panel.
    pub module_url: Option<String>,
    /// The URL to the JavaScript file for the panel.
    pub js_url: Option<String>,
    /// The name of the custom panel.
    pub name: String,
    /// Whether to trust external content in the panel.
    pub trust_external: bool,
}

impl fmt::Display for HassPanel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "HassPanel {{\n")?;
        write!(f, "  component_name: {},\n", self.component_name)?;
        write!(f, "  config: {:?},\n", self.config)?;
        write!(f, "  icon: {:?},\n", self.icon)?;
        write!(f, "  require_admin: {},\n", self.require_admin)?;
        write!(f, "  title: {:?},\n", self.title)?;
        write!(f, "  url_path: {},\n", self.url_path)?;
        write!(f, "}}")?;
        Ok(())
    }
}

impl fmt::Display for HassPanelConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "HassPanelConfig {{\n")?;
        write!(f, "  custom_panel: {:?},\n", self.custom_panel)?;
        write!(f, "  mode: {:?},\n", self.mode)?;
        write!(f, "  title: {:?},\n", self.title)?;
        write!(f, "}}")?;
        Ok(())
    }
}

impl fmt::Display for HassCustomPanelConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "HassCustomPanelConfig {{\n")?;
        write!(f, "  embed_iframe: {},\n", self.embed_iframe)?;
        write!(f, "  module_url: {:?},\n", self.module_url)?;
        write!(f, "  js_url: {:?},\n", self.js_url)?;
        write!(f, "  name: {},\n", self.name)?;
        write!(f, "  trust_external: {},\n", self.trust_external)?;
        write!(f, "}}")?;
        Ok(())
    }
}
