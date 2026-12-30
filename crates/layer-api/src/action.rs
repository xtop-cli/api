use serde::{Deserialize, Serialize};
use serde_json::Value;

/// One interactive action a layer exposes.
///
/// The kernel routes matching key chords to the layer as a `command`
/// operation with the action id, or a layer can expose its own keys/commands.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct LayerAction {
    /// Stable action id, unique inside the layer.
    pub id: String,
    /// Short title shown in help/overlays.
    pub title: String,
    /// Longer description.
    pub description: String,
    /// Default key chords (`q`, `enter`, `ctrl-r`, ...).
    pub keys: Vec<String>,
    /// Optional action parameters forwarded with the command.
    pub params: Option<Value>,
}

impl LayerAction {
    /// Build an action with an id, title and default keys.
    pub fn new(id: impl Into<String>, title: impl Into<String>, keys: &[&str]) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            description: String::new(),
            keys: keys.iter().map(|key| (*key).to_string()).collect(),
            params: None,
        }
    }
}
