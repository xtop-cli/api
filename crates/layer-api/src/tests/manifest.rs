use crate::{
    ConfigField, ConfigKind, GuestRuntime, LayerAction, LayerCommand, LayerLimits, LayerManifest,
    LayerRuntime, LAYER_KIND,
};

fn sample() -> LayerManifest {
    LayerManifest {
        name: "net".into(),
        version: "0.1.0".into(),
        description: "Network monitor".into(),
        entry: Some("bin/xtop-layer-net".into()),
        sdk_version: "0.0.1".into(),
        min_xtop_version: "0.1.3".into(),
        commands: vec![LayerCommand {
            name: "top".into(),
            description: "Continuous monitor".into(),
            usage: "xtop net top".into(),
            ..LayerCommand::default()
        }],
        actions: vec![LayerAction::new("refresh", "Refresh", &["r"])],
        config: crate::ConfigSchema {
            fields: vec![ConfigField {
                key: "compact".into(),
                kind: ConfigKind::Bool,
                default: serde_json::json!(true),
                ..ConfigField::default()
            }],
        },
        ..LayerManifest::default()
    }
}

#[test]
fn manifest_defaults_and_round_trip() {
    let manifest = sample();
    assert_eq!(manifest.kind, LAYER_KIND);
    assert_eq!(manifest.runtime, LayerRuntime::Native);
    assert_eq!(manifest.limits.render_timeout_ms, 80);
    let json = serde_json::to_string(&manifest).unwrap();
    let decoded: LayerManifest = serde_json::from_str(&json).unwrap();
    assert_eq!(decoded.name, "net");
    assert_eq!(decoded.config.fields[0].key, "compact");
    assert!(manifest.validate().is_ok());
}

#[test]
fn manifest_validation_rejects_bad_shapes() {
    let mut manifest = sample();
    manifest.name.clear();
    assert!(manifest.validate().is_err());

    let mut manifest = sample();
    manifest.kind = "addon".into();
    assert!(manifest.validate().is_err());

    let mut manifest = sample();
    manifest.entry = None;
    assert!(manifest.validate().is_err());

    let mut manifest = sample();
    manifest.commands.push(manifest.commands[0].clone());
    assert!(manifest.validate().is_err());

    let mut manifest = sample();
    manifest.actions.push(manifest.actions[0].clone());
    assert!(manifest.validate().is_err());

    let mut manifest = sample();
    manifest
        .config
        .fields
        .push(manifest.config.fields[0].clone());
    assert!(manifest.validate().is_err());

    let mut manifest = sample();
    manifest.limits.render_timeout_ms = 0;
    assert!(manifest.validate().is_err());

    let mut manifest = sample();
    manifest.runtime = LayerRuntime::Wasm;
    manifest.provides = vec!["wasm".into()];
    assert!(manifest.validate().is_err());
}

#[test]
fn provider_manifest_declares_guest_runtime() {
    let mut manifest = sample();
    manifest.name = "wasm".into();
    manifest.provides = vec!["wasm".into()];
    manifest.guest_runtime = Some(GuestRuntime {
        id: "wasm".into(),
        protocol: 1,
        extensions: vec!["wasm".into()],
        magic_hex: "0061736d".into(),
    });
    assert!(manifest.validate().is_ok());
    manifest.guest_runtime.as_mut().unwrap().magic_hex = "zz".into();
    assert!(manifest.validate().is_err());
    assert_eq!(LayerLimits::default().command_timeout_ms, 30_000);
}
