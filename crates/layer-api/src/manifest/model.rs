use serde::{Deserialize, Serialize};

use crate::action::LayerAction;
use crate::command::LayerCommand;
use crate::config::ConfigSchema;
use crate::provider::GuestRuntime;
use crate::state::LayerStateField;

use super::{LayerLimits, LayerRuntime, LAYER_KIND, LAYER_MANIFEST_VERSION};

/// Layer manifest stored as `xtop-layer.json` at the repo/package root.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct LayerManifest {
    pub manifest_version: u32,
    pub name: String,
    pub version: String,
    pub description: String,
    pub kind: String,
    pub runtime: LayerRuntime,
    pub entry: Option<String>,
    pub sdk_version: String,
    pub min_xtop_version: String,
    pub limits: LayerLimits,
    /// Capabilities the layer provides to other layers/addons (`wasm`, ...).
    pub provides: Vec<String>,
    pub commands: Vec<LayerCommand>,
    pub actions: Vec<LayerAction>,
    pub config: ConfigSchema,
    pub state: Vec<LayerStateField>,
    /// Provider declaration when this layer hosts a guest runtime.
    pub guest_runtime: Option<GuestRuntime>,
}

impl Default for LayerManifest {
    fn default() -> Self {
        Self {
            manifest_version: LAYER_MANIFEST_VERSION,
            name: String::new(),
            version: String::new(),
            description: String::new(),
            kind: LAYER_KIND.to_string(),
            runtime: LayerRuntime::Native,
            entry: None,
            sdk_version: String::new(),
            min_xtop_version: String::new(),
            limits: LayerLimits::default(),
            provides: Vec::new(),
            commands: Vec::new(),
            actions: Vec::new(),
            config: ConfigSchema::default(),
            state: Vec::new(),
            guest_runtime: None,
        }
    }
}
