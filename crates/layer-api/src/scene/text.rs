use serde::{Deserialize, Serialize};

use xtop_addon_api::widget::Align;

use super::SceneStyle;

/// One styled text run.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct TextSpan {
    pub text: String,
    pub style: Option<SceneStyle>,
}

/// Text leaf node (theme roles; wrapping/alignment handled by xtop).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct TextNode {
    pub spans: Vec<TextSpan>,
    pub style: Option<SceneStyle>,
    pub align: Align,
    pub wrap: bool,
}

impl TextNode {
    /// Build a single-span plain text node.
    pub fn plain(text: impl Into<String>) -> Self {
        Self {
            spans: vec![TextSpan {
                text: text.into(),
                style: None,
            }],
            ..Self::default()
        }
    }
}
