use super::support::sample;
use crate::{AddonProtocol, ADDON_SCHEMA};

#[test]
fn validate_accepts_executable_and_data_addons() {
    assert!(sample(AddonProtocol::ProcessJsonV1, Some("bin/sample"))
        .validate()
        .is_ok());
    assert!(sample(AddonProtocol::WasmV1, Some("sample.wasm"))
        .validate()
        .is_ok());
    assert!(sample(AddonProtocol::DataV1, None).validate().is_ok());
}

#[test]
fn validate_rejects_bad_schema_and_empty_fields() {
    let mut manifest = sample(AddonProtocol::ProcessJsonV1, Some("bin/sample"));
    manifest.schema = ADDON_SCHEMA + 1;
    assert!(manifest.validate().unwrap_err().contains("schema"));

    let mut manifest = sample(AddonProtocol::ProcessJsonV1, Some("bin/sample"));
    manifest.id = "  ".to_string();
    assert!(manifest.validate().unwrap_err().contains("id"));

    let mut manifest = sample(AddonProtocol::ProcessJsonV1, Some("bin/sample"));
    manifest.name.clear();
    assert!(manifest.validate().unwrap_err().contains("name"));

    let mut manifest = sample(AddonProtocol::ProcessJsonV1, Some("bin/sample"));
    manifest.version.clear();
    assert!(manifest.validate().unwrap_err().contains("version"));
}

#[test]
fn validate_checks_entrypoint_per_protocol() {
    for protocol in [AddonProtocol::ProcessJsonV1, AddonProtocol::WasmV1] {
        let err = sample(protocol, None).validate().unwrap_err();
        assert!(err.contains("entrypoint"));
        let err = sample(protocol, Some("   ")).validate().unwrap_err();
        assert!(err.contains("entrypoint"));
    }
    let err = sample(AddonProtocol::DataV1, Some("data.json"))
        .validate()
        .unwrap_err();
    assert!(err.contains("entrypoint"));
}
