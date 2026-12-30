use crate::scene::{Scene, SceneNode, TextNode};
use crate::{
    AdminInfo, LayerDescription, LayerOperation, LayerRequest, LayerResponse, LayerState,
    LayerStateField, Size, SortState,
};
use xtop_addon_api::model::SystemSnapshot;

#[test]
fn request_constructors_and_wire_round_trip() {
    let describe = LayerRequest::describe(
        "net",
        Some(AdminInfo {
            name: "net".into(),
            version: "0.1.0".into(),
            description: "network".into(),
        }),
    )
    .with_id(7);
    assert_eq!(describe.operation, LayerOperation::Describe);
    assert!(describe.is_current());
    let json = serde_json::to_string(&describe).unwrap();
    assert!(json.contains("\"operation\":\"describe\""));
    let decoded: LayerRequest = serde_json::from_str(&json).unwrap();
    assert_eq!(decoded.id, 7);

    let state = LayerState {
        focus: Some("procs".into()),
        selection: Some("pid:1".into()),
        search: "ssh".into(),
        sort: Some(SortState {
            column: "cpu".into(),
            descending: true,
        }),
        fullscreen: None,
    };
    let render = LayerRequest::render(
        "net",
        SystemSnapshot::default(),
        Size::new(120, 40),
        state.retain_declared(&[LayerStateField::Selection, LayerStateField::Sort]),
        serde_json::json!({"compact": true}),
    )
    .with_id(8);
    assert_eq!(render.operation, LayerOperation::Render);
    assert_eq!(render.size, Size::new(120, 40));
    assert_eq!(render.state.search, "");
    assert_eq!(render.state.selection.as_deref(), Some("pid:1"));
    assert!(render.state.sort.is_some());
    let json = serde_json::to_string(&render).unwrap();
    let decoded: LayerRequest = serde_json::from_str(&json).unwrap();
    assert_eq!(decoded.size.width, 120);
    assert!(decoded.snapshot.is_some());

    let command = LayerRequest::command("net", "refresh", vec!["--json".into()]);
    assert_eq!(command.operation, LayerOperation::Command);
    assert_eq!(
        LayerRequest::shutdown("net").operation,
        LayerOperation::Shutdown
    );
    assert_eq!(LayerOperation::Shutdown.as_str(), "shutdown");
}

#[test]
fn response_helpers_and_description_round_trip() {
    let scene = Scene::new(SceneNode::Text(TextNode::plain("ok")));
    let response = LayerResponse::scene(3, scene);
    assert!(!response.is_error());
    assert!(response.scene.is_some());
    let json = serde_json::to_string(&response).unwrap();
    let decoded: LayerResponse = serde_json::from_str(&json).unwrap();
    assert_eq!(decoded.id, 3);

    let description = LayerDescription::new("net", "0.1.0");
    assert_eq!(description.kind, "layer");
    let response = LayerResponse::description(4, description);
    assert!(response.description.is_some());

    let text = LayerResponse::text(5, "done");
    assert_eq!(text.stdout, "done");
    assert_eq!(text.exit_code, 0);

    let failed = LayerResponse::error(6, "boom");
    assert!(failed.is_error());
    assert_eq!(failed.exit_code, 1);
    assert_eq!(failed.error.as_deref(), Some("boom"));
    assert_eq!(LayerResponse::ok(1).id, 1);
}
