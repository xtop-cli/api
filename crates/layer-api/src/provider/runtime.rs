use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::PROVIDER_PROTOCOL_VERSION;

/// Guest runtime declaration in a provider layer manifest (`guest_runtime`).
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct GuestRuntime {
    /// Runtime id (`wasm`).
    pub id: String,
    /// Provider bridge protocol version.
    pub protocol: u32,
    /// Guest file extensions handled by the provider (`wasm`).
    pub extensions: Vec<String>,
    /// Leading magic bytes as hex (`0061736d` for WASM).
    pub magic_hex: String,
}

impl Default for GuestRuntime {
    fn default() -> Self {
        Self {
            id: String::new(),
            protocol: PROVIDER_PROTOCOL_VERSION,
            extensions: Vec::new(),
            magic_hex: String::new(),
        }
    }
}

impl GuestRuntime {
    /// Validate id, protocol version, extensions and magic bytes.
    pub fn validate(&self) -> Result<(), String> {
        if self.id.trim().is_empty() {
            return Err("guest_runtime.id must not be empty".to_string());
        }
        if self.protocol != PROVIDER_PROTOCOL_VERSION {
            return Err(format!(
                "unsupported guest_runtime.protocol {} (expected {})",
                self.protocol, PROVIDER_PROTOCOL_VERSION
            ));
        }
        if self.extensions.iter().any(|ext| ext.trim().is_empty()) {
            return Err("guest_runtime.extensions must not contain empty values".to_string());
        }
        let magic = self.magic_hex.trim();
        let valid_hex =
            magic.len().is_multiple_of(2) && magic.chars().all(|c| c.is_ascii_hexdigit());
        if magic.is_empty() || !valid_hex {
            return Err("guest_runtime.magic_hex must be non-empty even-length hex".to_string());
        }
        Ok(())
    }
}

/// Kind of guest a runtime provider can host.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GuestKind {
    Plugin,
    Effect,
    Widget,
    Extension,
    Layer,
    Command,
}

/// Descriptor of a guest artifact handed to a runtime provider.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct GuestDescriptor {
    pub kind: Option<GuestKind>,
    pub runtime: String,
    pub path: String,
    pub entry: Option<String>,
    pub manifest: Option<Value>,
}
