use serde::{Deserialize, Serialize};

use crate::action::LayerAction;
use crate::command::LayerCommand;
use crate::config::ConfigSchema;
use crate::state::LayerStateField;

use super::manifest::LAYER_KIND;

/// Dynamic metadata returned by a layer for the `describe` operation.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct LayerDescription {
    pub name: String,
    pub version: String,
    pub kind: String,
    pub description: String,
    pub usage: String,
    /// Commands with per-level flags and `--help` metadata.
    pub commands: Vec<LayerCommand>,
    /// Interactive actions with default key chords.
    pub actions: Vec<LayerAction>,
    /// Config schema; xtop stores `config.json` per layer.
    pub config: ConfigSchema,
    /// Host state fields the layer wants on every render.
    pub state: Vec<LayerStateField>,
}

impl Default for LayerDescription {
    fn default() -> Self {
        Self {
            name: String::new(),
            version: String::new(),
            kind: LAYER_KIND.to_string(),
            description: String::new(),
            usage: String::new(),
            commands: Vec::new(),
            actions: Vec::new(),
            config: ConfigSchema::default(),
            state: Vec::new(),
        }
    }
}

impl LayerDescription {
    /// Build a minimal description for `name`/`version`.
    pub fn new(name: impl Into<String>, version: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            version: version.into(),
            ..Self::default()
        }
    }
}
