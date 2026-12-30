//! Exhaustive wire-value checks: adding a variant breaks compilation here.

use crate::widget::*;

fn op_tag(op: &Op) -> &'static str {
    match op {
        Op::Block { .. } => "block",
        Op::Text { .. } => "text",
        Op::Gauge { .. } => "gauge",
        Op::Bar { .. } => "bar",
        Op::Sparkline { .. } => "sparkline",
        Op::Chart { .. } => "chart",
    }
}

fn rect() -> Rect {
    Rect::full(10, 5)
}

fn op_samples() -> Vec<Op> {
    vec![
        Op::Block {
            rect: rect(),
            border: Border::Native,
            title: None,
            fg: None,
            bg: None,
        },
        Op::Text {
            rect: rect(),
            spans: vec![Span::new("text")],
            align: Align::Left,
            wrap: false,
        },
        Op::Gauge {
            rect: rect(),
            ratio: 0.5,
            label: None,
            fg: None,
            bg: None,
            border: None,
        },
        Op::Bar {
            rect: rect(),
            ratio: 0.5,
            label: None,
            fg: None,
            bg: None,
            border: None,
        },
        Op::Sparkline {
            rect: rect(),
            data: vec![1.0],
            fg: None,
            bg: None,
        },
        Op::Chart {
            rect: rect(),
            datasets: vec![Dataset {
                name: "d".into(),
                points: vec![[0.0, 1.0]],
                color: None,
            }],
            x_bounds: None,
            y_bounds: None,
            border: None,
            fg: None,
            bg: None,
            marker: Marker::Braille,
        },
    ]
}

#[test]
fn op_variants_use_snake_case_tags() {
    for op in op_samples() {
        let value = serde_json::to_value(&op).unwrap();
        assert_eq!(value["op"], op_tag(&op));
    }
}
