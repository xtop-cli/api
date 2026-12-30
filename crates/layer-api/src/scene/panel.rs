use serde::{Deserialize, Serialize};
use xtop_addon_api::widget::Border;

use super::{SceneNode, SceneStyle};

/// Bordered/titled panel around one child node.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct PanelNode {
    pub title: Option<String>,
    pub border: Option<Border>,
    pub style: Option<SceneStyle>,
    pub content: Box<SceneNode>,
}
