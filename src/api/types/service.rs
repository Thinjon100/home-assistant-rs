use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::fmt;

/// This object represents the collection of Home Assistant Services
///
/// This will get a dump of the current services in Home Assistant.
/// [Fetch Services](https://developers.home-assistant.io/docs/api/websocket/#fetching-services)
/// A collection of all available services in Home Assistant, grouped by domain.
///
/// See the [Home Assistant documentation](https://developers.home-assistant.io/docs/api/websocket/#fetching-services) for more details.
#[derive(Debug, Serialize, Deserialize, PartialEq)]
pub struct HassServices(pub Domain);

/// A map of domain names to their associated services.
pub type Domain = HashMap<String, ServiceName>;

/// A map of service names to their service definitions.
pub type ServiceName = HashMap<String, HassService>;

/// This object represents the Home Assistant Service
///
/// This will get a dump of the current services in Home Assistant.
/// [Fetch Services](https://developers.home-assistant.io/docs/api/websocket/#fetching-services)
/// Represents a single service definition in Home Assistant.
#[derive(Debug, Serialize, Deserialize, PartialEq)]
pub struct HassService {
    /// The human-readable name of the service.
    pub name: Option<String>,
    /// A description of what the service does.
    pub description: Option<String>,
    /// The fields (arguments) accepted by the service.
    pub fields: FieldName,
}

/// A map of field names to their definitions.
pub type FieldName = HashMap<String, Field>;

/// Represents a single field (argument) in a service call.
#[derive(Debug, Serialize, Deserialize, PartialEq)]
pub struct Field {
    /// The human-readable name of the field.
    pub name: Option<String>,
    /// A description of what the field is used for.
    pub description: Option<String>,
    /// An example value for the field.
    pub example: Option<Value>,
}

impl fmt::Display for HassServices {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "HassServices {{\n")?;
        write!(f, "  domain: {{\n")?;
        for (domain_name, service_name) in &self.0 {
            write!(f, "    {}: {{\n", domain_name)?;
            for (service_name, hass_service) in service_name {
                write!(f, "      {}: {{\n", service_name)?;
                write!(f, "        name: {:?},\n", hass_service.name)?;
                write!(f, "        description: {:?},\n", hass_service.description)?;
                write!(f, "        fields: {{\n")?;
                for (field_name, field) in &hass_service.fields {
                    write!(f, "          {}: {{\n", field_name)?;
                    write!(f, "            name: {:?},\n", field.name)?;
                    write!(f, "            description: {:?},\n", field.description)?;
                    write!(f, "            example: {:?},\n", field.example)?;
                    write!(f, "          }},\n")?;
                }
                write!(f, "        }},\n")?;
                write!(f, "      }},\n")?;
            }
            write!(f, "    }},\n")?;
        }
        write!(f, "  }},\n")?;
        write!(f, "}}")?;
        Ok(())
    }
}

impl fmt::Display for HassService {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "    name: {:?},\n", self.name)?;
        write!(f, "    description: {:?},\n", self.description)?;
        write!(f, "    fields: {{\n")?;
        for (field_name, field) in &self.fields {
            write!(f, "      {}: {{\n", field_name)?;
            write!(f, "          name: {:?},\n", field.name)?;
            write!(f, "          description: {:?},\n", field.description)?;
            write!(f, "          example: {:?},\n", field.example)?;
            write!(f, "          }},\n")?;
        }
        Ok(())
    }
}

impl HassServices {
    /// Returns a list of all available domains.
    pub fn list_domains(&self) -> Vec<String> {
        self.0.keys().cloned().collect()
    }

    /// Returns a list of all services available in the specified domain.
    pub fn list_services(&self, user_provided_domain: &str) -> Option<Vec<(String, &HassService)>> {
        self.0.get(user_provided_domain).map(|service_name| {
            service_name
                .iter()
                .map(|(name, hass_service)| (name.clone(), hass_service))
                .collect()
        })
    }
}
