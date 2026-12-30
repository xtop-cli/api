use crate::widget::*;

fn border_wire(border: Border) -> &'static str {
    match border {
        Border::Native => "native",
        Border::Rounded => "rounded",
        Border::Double => "double",
        Border::Plain => "plain",
        Border::Ascii => "ascii",
    }
}

fn align_wire(align: Align) -> &'static str {
    match align {
        Align::Left => "left",
        Align::Center => "center",
        Align::Right => "right",
    }
}

fn marker_wire(marker: Marker) -> &'static str {
    match marker {
        Marker::Braille => "braille",
        Marker::Dot => "dot",
        Marker::Block => "block",
        Marker::HalfBlock => "half_block",
        Marker::Bar => "bar",
    }
}

#[test]
fn enum_variants_use_snake_case_wire_values() {
    for border in [
        Border::Native,
        Border::Rounded,
        Border::Double,
        Border::Plain,
        Border::Ascii,
    ] {
        let wire = serde_json::to_string(&border).unwrap();
        assert_eq!(wire, format!("\"{}\"", border_wire(border)));
    }
    for align in [Align::Left, Align::Center, Align::Right] {
        let wire = serde_json::to_string(&align).unwrap();
        assert_eq!(wire, format!("\"{}\"", align_wire(align)));
    }
    for marker in [
        Marker::Braille,
        Marker::Dot,
        Marker::Block,
        Marker::HalfBlock,
        Marker::Bar,
    ] {
        let wire = serde_json::to_string(&marker).unwrap();
        assert_eq!(wire, format!("\"{}\"", marker_wire(marker)));
    }
}

#[test]
fn color_is_a_24_bit_rgb_triple() {
    let color: Color = [255, 128, 0];
    assert_eq!(serde_json::to_string(&color).unwrap(), "[255,128,0]");
    assert_eq!(ABI_VERSION, "1");
}
