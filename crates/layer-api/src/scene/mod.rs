use serde::{Deserialize, Serialize};

/// Scene tree version.
pub const SCENE_VERSION: u32 = 1;

/// `Draw` ops version (same primitives as the widget wire).
pub const DRAW_OPS_VERSION: u32 = 1;

mod leaf;
mod node;
mod panel;
mod split;
mod style;
mod table;
mod text;
mod validate;

pub use leaf::{BarNode, ChartNode, DrawNode, GaugeNode, SparklineNode, WidgetNode};
pub use node::SceneNode;
pub use panel::PanelNode;
pub use split::{Size, SplitChild, SplitDirection, SplitNode};
pub use style::{SceneStyle, ThemeColor};
pub use table::{ProcessColumn, ProcessTableNode, TableCell, TableColumn, TableNode, TableRow};
pub use text::{TextNode, TextSpan};

/// A declarative scene returned by a layer for one render.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Scene {
    #[serde(default = "default_scene_version")]
    pub version: u32,
    pub root: SceneNode,
}

fn default_scene_version() -> u32 {
    SCENE_VERSION
}

impl Default for Scene {
    fn default() -> Self {
        Self {
            version: SCENE_VERSION,
            root: SceneNode::default(),
        }
    }
}

impl Scene {
    /// Wrap a root node with the current scene version.
    pub fn new(root: SceneNode) -> Self {
        Self {
            version: SCENE_VERSION,
            root,
        }
    }

    /// Validate version, node-count cap and `Draw` op/version caps.
    pub fn validate(&self, max_nodes: usize, max_draw_ops: usize) -> Result<(), String> {
        validate::validate(self, max_nodes, max_draw_ops)
    }
}
