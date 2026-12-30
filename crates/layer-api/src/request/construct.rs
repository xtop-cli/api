use serde_json::Value;
use xtop_addon_api::model::SystemSnapshot;

use crate::state::LayerState;
use crate::theme::LayerTheme;

use super::{AdminInfo, LayerOperation, LayerRequest, Size};

impl LayerRequest {
    fn base(layer: &str, operation: LayerOperation) -> Self {
        Self {
            layer: layer.to_string(),
            operation,
            ..Self::default()
        }
    }

    /// Build a `describe` request.
    pub fn describe(layer: impl Into<String>, admin: Option<AdminInfo>) -> Self {
        Self {
            admin,
            ..Self::base(&layer.into(), LayerOperation::Describe)
        }
    }

    /// Build a `render` request for one snapshot/size/state/config.
    pub fn render(
        layer: impl Into<String>,
        snapshot: SystemSnapshot,
        size: Size,
        state: LayerState,
        config: Value,
    ) -> Self {
        Self {
            snapshot: Some(snapshot),
            size,
            state,
            config,
            ..Self::base(&layer.into(), LayerOperation::Render)
        }
    }

    /// Build a `command` request for a layer command or action.
    pub fn command(
        layer: impl Into<String>,
        command: impl Into<String>,
        args: Vec<String>,
    ) -> Self {
        Self {
            command: command.into(),
            args,
            ..Self::base(&layer.into(), LayerOperation::Command)
        }
    }

    /// Build a `shutdown` request.
    pub fn shutdown(layer: impl Into<String>) -> Self {
        Self::base(&layer.into(), LayerOperation::Shutdown)
    }

    /// Set the active theme and tick metadata (builder).
    pub fn with_theme(mut self, theme: LayerTheme) -> Self {
        self.theme = Some(theme);
        self
    }

    /// Set the request id (builder).
    pub fn with_id(mut self, id: u64) -> Self {
        self.id = id;
        self
    }

    /// Whether this request matches the current protocol version and kind.
    pub fn is_current(&self) -> bool {
        self.version == crate::manifest::LAYER_PROTOCOL_VERSION
            && self.kind == crate::manifest::LAYER_KIND
    }
}
