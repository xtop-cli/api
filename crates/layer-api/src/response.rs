use serde::{Deserialize, Serialize};

use crate::description::LayerDescription;
use crate::scene::Scene;
use crate::state::LayerState;

/// Response written by a layer for every request, one JSON object per line.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct LayerResponse {
    /// Echo of the request `id`.
    pub id: u64,
    /// Process exit code for CLI command responses.
    pub exit_code: i32,
    /// Text printed by the core for command responses.
    pub stdout: String,
    /// Diagnostics printed to stderr by the core.
    pub stderr: String,
    /// Set when the operation failed; the host keeps the last good frame.
    pub error: Option<String>,
    /// Scene returned for `render`.
    pub scene: Option<Scene>,
    /// Description returned for `describe`.
    pub description: Option<LayerDescription>,
    /// Updated host state requested by the layer (filtered by declared fields).
    pub state: Option<LayerState>,
}

impl LayerResponse {
    /// Empty successful response.
    pub fn ok(id: u64) -> Self {
        Self {
            id,
            ..Self::default()
        }
    }

    /// Plain text command response.
    pub fn text(id: u64, stdout: impl Into<String>) -> Self {
        Self {
            id,
            stdout: stdout.into(),
            ..Self::default()
        }
    }

    /// Render response carrying a scene.
    pub fn scene(id: u64, scene: Scene) -> Self {
        Self {
            id,
            scene: Some(scene),
            ..Self::default()
        }
    }

    /// Describe response carrying layer metadata.
    pub fn description(id: u64, description: LayerDescription) -> Self {
        Self {
            id,
            description: Some(description),
            ..Self::default()
        }
    }

    /// Failed response; `error` is the diagnostic shown by the host.
    pub fn error(id: u64, error: impl Into<String>) -> Self {
        Self {
            id,
            exit_code: 1,
            error: Some(error.into()),
            ..Self::default()
        }
    }

    /// Attach a host-state update (builder).
    pub fn with_state(mut self, state: LayerState) -> Self {
        self.state = Some(state);
        self
    }

    /// Whether this response reports an error or non-zero exit code.
    pub fn is_error(&self) -> bool {
        self.error.is_some() || self.exit_code != 0
    }
}
