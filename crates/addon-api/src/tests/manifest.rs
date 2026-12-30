use super::support::sample;
use crate::{AddonKind, AddonManifest, AddonProtocol, ADDON_SCHEMA};

#[test]
fn manifest_serde_round_trip() {
    let manifest = sample(AddonProtocol::ProcessJsonV1, Some("bin/sample"));
    let json = serde_json::to_string(&manifest).unwrap();
    assert!(json.contains("\"kind\":\"plugin\""));
    assert!(json.contains("\"protocol\":\"process_json_v1\""));
    let decoded: AddonManifest = serde_json::from_str(&json).unwrap();
    assert_eq!(decoded, manifest);
}

#[test]
fn manifest_serde_defaults_optional_fields() {
    let json =
        r#"{"id":"clock","name":"Clock","version":"0.1.0","kind":"theme","protocol":"data_v1"}"#;
    let manifest: AddonManifest = serde_json::from_str(json).unwrap();
    assert_eq!(manifest.schema, ADDON_SCHEMA);
    assert_eq!(manifest.entrypoint, None);
    assert_eq!(manifest.description, None);
    assert!(manifest.capabilities.is_empty());
    assert!(manifest.validate().is_ok());
}

#[test]
fn kind_dir_names_are_singular() {
    let kinds = [
        (AddonKind::Plugin, "plugin"),
        (AddonKind::Effect, "effect"),
        (AddonKind::Widget, "widget"),
        (AddonKind::Layout, "layout"),
        (AddonKind::Theme, "theme"),
        (AddonKind::Extension, "extension"),
    ];
    for (kind, dir) in kinds {
        assert_eq!(kind.dir_name(), dir);
        assert_eq!(kind.as_str(), dir);
        assert_eq!(serde_json::to_string(&kind).unwrap(), format!("\"{dir}\""));
    }
}

#[test]
fn protocol_wire_values_are_snake_case() {
    let protocols = [
        (AddonProtocol::ProcessJsonV1, "process_json_v1"),
        (AddonProtocol::DataV1, "data_v1"),
        (AddonProtocol::WasmV1, "wasm_v1"),
    ];
    for (protocol, wire) in protocols {
        assert_eq!(protocol.as_str(), wire);
        assert_eq!(
            serde_json::to_string(&protocol).unwrap(),
            format!("\"{wire}\"")
        );
        assert_eq!(
            serde_json::from_str::<AddonProtocol>(&format!("\"{wire}\"")).unwrap(),
            protocol
        );
    }
}
