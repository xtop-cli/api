//! Effect frame wire types for `frame` process requests.

use serde::{Deserialize, Serialize};

/// A terminal color in the effect wire format.
///
/// The serialized form is externally tagged snake_case: `"reset"`,
/// `{"indexed":N}` or `{"rgb":[r,g,b]}`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EffectColor {
    Reset,
    Indexed(u8),
    Rgb(u8, u8, u8),
}

/// One rendered terminal cell.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EffectCell {
    pub x: u16,
    pub y: u16,
    pub symbol: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fg: Option<EffectColor>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bg: Option<EffectColor>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub modifiers: Vec<String>,
}

/// A full rendered frame sent to an effect addon.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EffectFrame {
    pub width: u16,
    pub height: u16,
    pub elapsed_ms: u64,
    pub cells: Vec<EffectCell>,
}

/// Cells an effect wants to overwrite; an empty patch is a no-op.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct EffectPatch {
    #[serde(default)]
    pub cells: Vec<EffectCell>,
}

#[cfg(test)]
mod tests {
    use super::{EffectCell, EffectColor, EffectPatch};

    #[test]
    fn colors_use_the_external_tagged_wire_form() {
        assert_eq!(
            serde_json::to_string(&EffectColor::Reset).unwrap(),
            "\"reset\""
        );
        assert_eq!(
            serde_json::to_string(&EffectColor::Indexed(4)).unwrap(),
            r#"{"indexed":4}"#
        );
        assert_eq!(
            serde_json::to_string(&EffectColor::Rgb(255, 0, 0)).unwrap(),
            r#"{"rgb":[255,0,0]}"#
        );

        let color: EffectColor = serde_json::from_str(r#"{"rgb":[1,2,3]}"#).unwrap();
        assert_eq!(color, EffectColor::Rgb(1, 2, 3));
    }

    #[test]
    fn patches_parse_from_effect_addons() {
        let json = r#"{"cells":[{"x":0,"y":0,"symbol":"*","fg":{"rgb":[255,0,0]},"bg":null,"modifiers":["Bold"]}]}"#;
        let patch: EffectPatch = serde_json::from_str(json).unwrap();
        assert_eq!(
            patch.cells[0],
            EffectCell {
                x: 0,
                y: 0,
                symbol: "*".to_string(),
                fg: Some(EffectColor::Rgb(255, 0, 0)),
                bg: None,
                modifiers: vec!["Bold".to_string()],
            }
        );
        assert_eq!(EffectPatch::default().cells.len(), 0);
    }
}
