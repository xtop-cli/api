use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// Value type declared by a layer config field.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ConfigKind {
    #[default]
    String,
    Bool,
    Integer,
    Number,
    Enum,
    List,
    Object,
}

/// One field of a layer's configuration schema.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct ConfigField {
    /// Key inside the layer's `config.json` object.
    pub key: String,
    /// Human-readable label.
    pub label: String,
    /// Description shown by config commands/help.
    pub description: String,
    /// Expected value kind.
    pub kind: ConfigKind,
    /// Default value used when the user has not set the key.
    pub default: Value,
    /// Allowed strings for [`ConfigKind::Enum`].
    pub options: Vec<String>,
}

impl Default for ConfigField {
    fn default() -> Self {
        Self {
            key: String::new(),
            label: String::new(),
            description: String::new(),
            kind: ConfigKind::String,
            default: Value::Null,
            options: Vec::new(),
        }
    }
}

/// Layer configuration schema: the layer declares its fields and xtop stores
/// `~/.config/xtop/layers/<name>/config.json`, passing it in render requests.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ConfigSchema {
    pub fields: Vec<ConfigField>,
}

impl ConfigSchema {
    /// Default config object assembled from each field's `default`.
    pub fn defaults(&self) -> Value {
        let mut map = Map::new();
        for field in &self.fields {
            map.insert(field.key.clone(), field.default.clone());
        }
        Value::Object(map)
    }

    /// Field lookup by key.
    pub fn field(&self, key: &str) -> Option<&ConfigField> {
        self.fields.iter().find(|field| field.key == key)
    }
}
