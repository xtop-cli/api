//! Wire-contract round trips, ported from the upstream widget contract.

use super::support::sample_state;
use crate::widget::*;

#[test]
fn state_round_trips_through_json() {
    let state = sample_state();
    let json = serde_json::to_string(&state).unwrap();
    let back: State = serde_json::from_str(&json).unwrap();
    assert_eq!(back.tick, 7);
    assert_eq!(back.snapshot.cpus[0].usage, 42.0);
    assert_eq!(back.config.theme, "tokio");
}

#[test]
fn draw_list_round_trips_with_tagged_ops() {
    let list = DrawList {
        ops: vec![
            Op::Block {
                rect: Rect::new(0, 0, 30, 8),
                border: Border::Rounded,
                title: Some("CPU".into()),
                fg: Some([200, 200, 200]),
                bg: None,
            },
            Op::Gauge {
                rect: Rect::new(1, 1, 28, 3),
                ratio: 0.42,
                label: Some("42%".into()),
                fg: Some([123, 216, 143]),
                bg: None,
                border: None,
            },
        ],
    };
    let json = serde_json::to_string(&list).unwrap();
    assert!(json.contains(r#""op":"block""#));
    assert!(json.contains(r#""op":"gauge""#));
    let back: DrawList = serde_json::from_str(&json).unwrap();
    assert_eq!(back.ops.len(), 2);
    match &back.ops[0] {
        Op::Block { border, .. } => assert_eq!(*border, Border::Rounded),
        _ => panic!("wrong op"),
    }
}

#[test]
fn draw_helpers_build_the_same_wire_shape() {
    let rect = Rect::full(4, 1);
    assert_eq!((rect.x, rect.y, rect.width, rect.height), (0, 0, 4, 1));
    let span = Span::new("hi").fg([1, 2, 3]).bg([4, 5, 6]).bold();
    assert_eq!(span.fg, Some([1, 2, 3]));
    assert_eq!(span.bg, Some([4, 5, 6]));
    assert!(span.bold);
    let mut list = DrawList::new();
    list.push(Op::Text {
        rect,
        spans: vec![span],
        align: Align::Center,
        wrap: true,
    });
    assert_eq!(serde_json::to_value(&list).unwrap()["ops"][0]["op"], "text");
}
