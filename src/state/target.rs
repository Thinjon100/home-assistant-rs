use serde::Serialize;

#[derive(Debug, Clone, Default, Serialize)]
/// Home Assistant service target.
pub struct HaServiceTarget {
    /// Entity IDs.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub entity_id: Vec<String>,
    /// Device IDs.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub device_id: Vec<String>,
    /// Area IDs.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub area_id: Vec<String>,
    /// Label IDs.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub label_id: Vec<String>,
}

impl HaServiceTarget {
    /// Creates a new `HaServiceTarget`.
    pub fn new() -> Self {
        Self::default()
    }

    /// The most common use case: Targeting a single entity.
    pub fn entity(id: impl Into<String>) -> Self {
        Self {
            entity_id: vec![id.into()],
            ..Default::default()
        }
    }

    /// Target a single area.
    pub fn area(id: impl Into<String>) -> Self {
        Self {
            area_id: vec![id.into()],
            ..Default::default()
        }
    }

    /// Adds an entity ID to the target.
    pub fn add_entity(mut self, id: impl Into<String>) -> Self {
        self.entity_id.push(id.into());
        self
    }

    /// Adds a device ID to the target.
    pub fn add_device(mut self, id: impl Into<String>) -> Self {
        self.device_id.push(id.into());
        self
    }

    /// Adds an area ID to the target.
    pub fn add_area(mut self, id: impl Into<String>) -> Self {
        self.area_id.push(id.into());
        self
    }

    /// Consumes the target and converts it into a JSON Value for the API.
    pub fn into_json(self) -> serde_json::Value {
        serde_json::to_value(self).expect("Failed to serialize HaServiceTarget")
    }
}

impl<T: Into<String>> From<T> for HaServiceTarget {
    fn from(id: T) -> Self {
        Self::entity(id)
    }
}
