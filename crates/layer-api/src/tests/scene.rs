use crate::scene::{
    DrawNode, GaugeNode, PanelNode, ProcessColumn, ProcessTableNode, Scene, SceneNode, Size,
    SplitChild, SplitDirection, SplitNode, TextNode,
};
use crate::state::SortState;
use xtop_addon_api::widget::{Border, Op, Rect};

fn sample_scene() -> Scene {
    let split = SplitNode {
        direction: SplitDirection::Vertical,
        children: vec![
            SplitChild {
                size: Size::Fixed(4),
                min: Some(3),
                max: Some(10),
                node: SceneNode::Text(TextNode::plain("network monitor")),
            },
            SplitChild {
                size: Size::Percent(60),
                min: None,
                max: None,
                node: SceneNode::Panel(PanelNode {
                    title: Some("Traffic".into()),
                    border: Some(Border::Rounded),
                    style: None,
                    content: Box::new(SceneNode::Gauge(GaugeNode {
                        ratio: 0.5,
                        label: Some("50%".into()),
                        style: None,
                        border: None,
                    })),
                }),
            },
            SplitChild {
                size: Size::Fill,
                min: None,
                max: None,
                node: SceneNode::ProcessTable(ProcessTableNode {
                    title: Some("Connections".into()),
                    pids: Some(vec![1, 2]),
                    columns: vec![
                        ProcessColumn::Pid,
                        ProcessColumn::Name,
                        ProcessColumn::Spark,
                    ],
                    sort: Some(SortState {
                        column: "cpu".into(),
                        descending: true,
                    }),
                    selected_pid: Some(2),
                    limit: Some(20),
                }),
            },
        ],
    };
    Scene::new(SceneNode::Split(split))
}

#[test]
fn scene_round_trips_and_validates() {
    let scene = sample_scene();
    scene.validate(64, 16).unwrap();
    let json = serde_json::to_string(&scene).unwrap();
    let decoded: Scene = serde_json::from_str(&json).unwrap();
    assert_eq!(serde_json::to_string(&decoded).unwrap(), json);
    assert!(json.contains("\"type\":\"split\""));
    assert!(json.contains("\"type\":\"process_table\""));
}

#[test]
fn scene_validation_enforces_caps_and_draw_version() {
    let scene = Scene::new(SceneNode::Draw(DrawNode {
        version: 2,
        ops: vec![],
    }));
    assert!(scene.validate(8, 8).is_err());

    let draw = SceneNode::Draw(DrawNode {
        version: 1,
        ops: vec![Op::Block {
            rect: Rect::new(0, 0, 4, 2),
            border: Border::Plain,
            title: Some("x".into()),
            fg: None,
            bg: None,
        }],
    });
    assert!(Scene::new(draw.clone()).validate(1, 1).is_ok());
    assert!(Scene::new(draw.clone()).validate(1, 0).is_err());
    assert!(Scene::new(draw).validate(0, 1).is_err());
}
