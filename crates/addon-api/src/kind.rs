//! Addon kinds and hosting protocols.

use serde::{Deserialize, Serialize};

/// The extension point an addon plugs into.
///
/// The serialized form is the lowercase kind used in `manifest.json` and in
/// the config directory name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AddonKind {
    Plugin,
    Effect,
    Widget,
    Layout,
    Theme,
    Extension,
}

impl AddonKind {
    /// Directory segment used under the kernel config root.
    ///
    /// Layout and theme assets keep their existing plural directories
    /// (`layouts/`, `themes/`); the kernel handles those two kinds separately.
    pub const fn dir_name(self) -> &'static str {
        match self {
            Self::Plugin => "plugin",
            Self::Effect => "effect",
            Self::Widget => "widget",
            Self::Layout => "layout",
            Self::Theme => "theme",
            Self::Extension => "extension",
        }
    }

    /// Whether this kind has no executable entrypoint.
    pub const fn is_asset(self) -> bool {
        matches!(self, Self::Layout | Self::Theme)
    }
}

/// How the host executes or loads an addon.
///
/// The serialized form is the `protocol` value in `manifest.json`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AddonProtocol {
    /// Line-delimited JSON over the entrypoint's stdin/stdout.
    ProcessJsonV1,
    /// A sandboxed WASM module loaded by the widget host.
    WasmV1,
}

impl AddonProtocol {
    /// The manifest and documentation spelling.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ProcessJsonV1 => "process_json_v1",
            Self::WasmV1 => "wasm_v1",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{AddonKind, AddonProtocol};

    #[test]
    fn kinds_use_the_manifest_wire_names() {
        let json = serde_json::to_string(&AddonKind::Plugin).unwrap();
        assert_eq!(json, "\"plugin\"");
        assert_eq!(AddonKind::Extension.dir_name(), "extension");
        assert!(AddonKind::Theme.is_asset());
        assert!(!AddonKind::Widget.is_asset());
    }

    #[test]
    fn protocols_use_the_manifest_wire_names() {
        let kind: AddonProtocol = serde_json::from_str("\"process_json_v1\"").unwrap();
        assert_eq!(kind, AddonProtocol::ProcessJsonV1);
        assert_eq!(kind.as_str(), "process_json_v1");
        let kind: AddonProtocol = serde_json::from_str("\"wasm_v1\"").unwrap();
        assert_eq!(kind, AddonProtocol::WasmV1);
    }
}
