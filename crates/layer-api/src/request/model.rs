use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use xtop_addon_api::model::SystemSnapshot;

use crate::manifest::{LAYER_KIND, LAYER_PROTOCOL_VERSION};
use crate::state::LayerState;
use crate::theme::LayerTheme;

use super::{AdminInfo, LayerOperation, Size};

fn default_version() -> u32 {
    LAYER_PROTOCOL_VERSION
}

fn default_kind() -> String {
    LAYER_KIND.to_string()
}

/// One line-delimited JSON request sent to a layer process.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct LayerRequest {
    #[serde(default = "default_version")]
    pub version: u32,
    pub id: u64,
    #[serde(default = "default_kind")]
    pub kind: String,
    pub layer: String,
    pub operation: LayerOperation,
    /// Command or action id (`command` operation).
    pub command: String,
    /// Positional arguments after the command/action.
    pub args: Vec<String>,
    pub cwd: Option<String>,
    pub env: BTreeMap<String, String>,
    /// Current system sample (`render` operation).
    pub snapshot: Option<SystemSnapshot>,
    /// Declared host UI state (`render` operation).
    pub state: LayerState,
    /// Available area in cells (`render` operation).
    pub size: Size,
    /// Layer `config.json` (`render`/`command` operations).
    pub config: Value,
    /// Monotonic tick counter (`render` operation).
    pub tick: u64,
    /// Unix time in seconds.
    pub unix_time: u64,
    /// Active xtop theme (`render` operation).
    pub theme: Option<LayerTheme>,
    /// Core admin metadata (`describe` operation).
    pub admin: Option<AdminInfo>,
}

impl Default for LayerRequest {
    fn default() -> Self {
        Self {
            version: default_version(),
            id: 0,
            kind: default_kind(),
            layer: String::new(),
            operation: LayerOperation::Command,
            command: String::new(),
            args: Vec::new(),
            cwd: None,
            env: BTreeMap::new(),
            snapshot: None,
            state: LayerState::default(),
            size: Size::default(),
            config: Value::Null,
            tick: 0,
            unix_time: 0,
            theme: None,
            admin: None,
        }
    }
}
