use crate::{GuestDescriptor, GuestKind, ProviderOperation, ProviderRequest, ProviderResponse};

#[test]
fn provider_request_round_trips_and_defaults() {
    let mut request = ProviderRequest::new(9, ProviderOperation::Execute);
    request.guest = Some(GuestDescriptor {
        kind: Some(GuestKind::Widget),
        runtime: "wasm".into(),
        path: "/tmp/widget.wasm".into(),
        entry: None,
        manifest: None,
    });
    request.method = "render".into();
    request.params = serde_json::json!({"state": {"tick": 1}});
    let json = serde_json::to_string(&request).unwrap();
    assert!(json.contains("\"operation\":\"execute\""));
    assert!(json.contains("\"kind\":\"widget\""));
    let decoded: ProviderRequest = serde_json::from_str(&json).unwrap();
    assert_eq!(decoded.id, 9);
    assert_eq!(decoded.method, "render");
    assert!(decoded.guest.is_some());

    let default = ProviderRequest::default();
    assert_eq!(default.version, 1);
    assert_eq!(default.operation, ProviderOperation::Detect);
}

#[test]
fn provider_operation_labels_and_response_helpers() {
    let cases = [
        (ProviderOperation::Detect, "detect"),
        (ProviderOperation::Describe, "describe"),
        (ProviderOperation::Execute, "execute"),
        (ProviderOperation::InstallFile, "install_file"),
        (ProviderOperation::DownloadInstall, "download_install"),
        (ProviderOperation::InstallSource, "install_source"),
        (ProviderOperation::NameFromPath, "name_from_path"),
        (ProviderOperation::PrebuiltResolve, "prebuilt_resolve"),
        (ProviderOperation::PrebuiltInstall, "prebuilt_install"),
    ];
    for (operation, label) in cases {
        assert_eq!(operation.as_str(), label);
        let json = serde_json::to_string(&operation).unwrap();
        assert_eq!(json, format!("\"{label}\""));
    }

    let ok = ProviderResponse::ok(1, serde_json::json!({"found": true}));
    assert!(!ok.is_error());
    let error = ProviderResponse::error(2, "missing provider");
    assert!(error.is_error());
    assert_eq!(error.error.as_deref(), Some("missing provider"));
    let round_trip: ProviderResponse =
        serde_json::from_str(&serde_json::to_string(&ok).unwrap()).unwrap();
    assert_eq!(round_trip.result, ok.result);
}
