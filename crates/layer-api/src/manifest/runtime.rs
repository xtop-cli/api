use serde::{Deserialize, Serialize};

/// Execution runtime of a layer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum LayerRuntime {
    /// Persistent native executable speaking JSON lines.
    #[default]
    Native,
    /// WASM guest served by an installed runtime provider.
    Wasm,
}

impl LayerRuntime {
    /// Wire string for this runtime.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Native => "native",
            Self::Wasm => "wasm",
        }
    }
}
