//! Installed addon manifest (`manifest.json`).

use std::path::{Component, Path};

use serde::{Deserialize, Serialize};

use crate::kind::{AddonKind, AddonProtocol};

/// Manifest schema version understood by this crate.
pub const MANIFEST_SCHEMA: u32 = 1;

/// The on-disk descriptor of one installed addon.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AddonManifest {
    /// Manifest schema version.
    pub schema: u32,
    /// Stable addon id, also the install directory name.
    pub id: String,
    /// Human-readable name.
    pub name: String,
    /// Addon version.
    pub version: String,
    /// Extension point served by the addon.
    pub kind: AddonKind,
    /// Hosting protocol.
    pub protocol: AddonProtocol,
    /// Entrypoint path relative to the addon directory.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entrypoint: Option<String>,
    /// Optional description.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Requested plugin capabilities, in `PluginCapability` spelling.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub capabilities: Vec<String>,
}

impl AddonManifest {
    /// Validate the manifest against the runtime addon contract.
    ///
    /// The error is a human-readable message suitable for logs and CLI
    /// output; the host rejects an addon whose manifest does not validate.
    pub fn validate(&self) -> Result<(), String> {
        if self.schema != MANIFEST_SCHEMA {
            return Err(format!(
                "unsupported manifest schema {}; expected {MANIFEST_SCHEMA}",
                self.schema
            ));
        }
        if !valid_id(&self.id) {
            return Err(format!(
                "invalid addon id '{}': use ASCII letters, digits, '-', '_' or '.'",
                self.id
            ));
        }
        if self.name.trim().is_empty() {
            return Err("addon name must not be empty".to_string());
        }
        if self.version.trim().is_empty() {
            return Err("addon version must not be empty".to_string());
        }
        if let Some(expected) = expected_protocol(self.kind) {
            if self.protocol != expected {
                return Err(format!(
                    "addon kind '{}' requires protocol '{}', got '{}'",
                    self.kind.dir_name(),
                    expected.as_str(),
                    self.protocol.as_str()
                ));
            }
        }
        match (self.kind.is_asset(), self.entrypoint.as_deref()) {
            (true, Some(_)) => {
                return Err(format!(
                    "addon kind '{}' must not declare an entrypoint",
                    self.kind.dir_name()
                ))
            }
            (false, None) => {
                return Err(format!(
                    "addon kind '{}' requires an entrypoint",
                    self.kind.dir_name()
                ))
            }
            (false, Some(entrypoint)) if safe_relative(entrypoint).is_none() => {
                return Err(format!(
                    "entrypoint '{entrypoint}' must be a relative path inside the addon"
                ))
            }
            _ => {}
        }
        Ok(())
    }
}

/// The only protocol a kind can be hosted with.
const fn expected_protocol(kind: AddonKind) -> Option<AddonProtocol> {
    match kind {
        AddonKind::Plugin | AddonKind::Effect | AddonKind::Extension => {
            Some(AddonProtocol::ProcessJsonV1)
        }
        AddonKind::Widget => Some(AddonProtocol::WasmV1),
        AddonKind::Layout | AddonKind::Theme => None,
    }
}

/// Whether an id is a single safe path segment.
pub fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id != "."
        && id != ".."
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
}

/// Whether a manifest entrypoint stays inside the addon directory.
pub fn safe_relative(value: &str) -> Option<&Path> {
    let path = Path::new(value);
    if path
        .components()
        .all(|component| matches!(component, Component::Normal(_) | Component::CurDir))
    {
        Some(path)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::{AddonManifest, MANIFEST_SCHEMA};
    use crate::kind::{AddonKind, AddonProtocol};

    fn manifest(kind: AddonKind, protocol: AddonProtocol) -> AddonManifest {
        AddonManifest {
            schema: MANIFEST_SCHEMA,
            id: "fixture".to_string(),
            name: "Fixture".to_string(),
            version: "0.1.0".to_string(),
            kind,
            protocol,
            entrypoint: Some("bin/entrypoint".to_string()),
            description: None,
            capabilities: Vec::new(),
        }
    }

    #[test]
    fn parses_the_runtime_manifest() {
        let json = r#"{
          "schema": 1,
          "id": "fixture",
          "name": "Fixture Addon",
          "version": "0.1.0",
          "kind": "plugin",
          "protocol": "process_json_v1",
          "entrypoint": "entrypoint.sh",
          "description": "Local test addon",
          "capabilities": ["ReadSystemInfo"]
        }"#;
        let manifest: AddonManifest = serde_json::from_str(json).unwrap();
        assert_eq!(manifest.kind, AddonKind::Plugin);
        assert_eq!(manifest.protocol, AddonProtocol::ProcessJsonV1);
        assert_eq!(manifest.capabilities, ["ReadSystemInfo"]);
        manifest.validate().unwrap();
    }

    #[test]
    fn rejects_unsafe_ids_and_entrypoints() {
        let mut value = manifest(AddonKind::Plugin, AddonProtocol::ProcessJsonV1);
        value.id = "../escape".to_string();
        assert!(value.validate().is_err());

        let mut value = manifest(AddonKind::Plugin, AddonProtocol::ProcessJsonV1);
        value.entrypoint = Some("/etc/passwd".to_string());
        assert!(value.validate().is_err());

        let mut value = manifest(AddonKind::Plugin, AddonProtocol::ProcessJsonV1);
        value.entrypoint = Some("../outside".to_string());
        assert!(value.validate().is_err());
    }

    #[test]
    fn enforces_kind_protocol_pairs() {
        let value = manifest(AddonKind::Widget, AddonProtocol::ProcessJsonV1);
        assert!(value.validate().is_err());
        let value = manifest(AddonKind::Plugin, AddonProtocol::WasmV1);
        assert!(value.validate().is_err());
        manifest(AddonKind::Widget, AddonProtocol::WasmV1)
            .validate()
            .unwrap();
    }

    #[test]
    fn assets_have_no_entrypoint_and_executables_require_one() {
        let mut value = manifest(AddonKind::Theme, AddonProtocol::WasmV1);
        value.entrypoint = None;
        value.validate().unwrap();
        value.entrypoint = Some("theme.json".to_string());
        assert!(value.validate().is_err());

        let mut value = manifest(AddonKind::Plugin, AddonProtocol::ProcessJsonV1);
        value.entrypoint = None;
        assert!(value.validate().is_err());
    }

    #[test]
    fn rejects_unknown_schema_and_empty_metadata() {
        let mut value = manifest(AddonKind::Plugin, AddonProtocol::ProcessJsonV1);
        value.schema = 2;
        assert!(value.validate().is_err());

        let mut value = manifest(AddonKind::Plugin, AddonProtocol::ProcessJsonV1);
        value.name = "  ".to_string();
        assert!(value.validate().is_err());

        let mut value = manifest(AddonKind::Plugin, AddonProtocol::ProcessJsonV1);
        value.version.clear();
        assert!(value.validate().is_err());
    }
}
