use serde::{Deserialize, Serialize};

use super::SceneNode;

/// Direction of a split container.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum SplitDirection {
    /// Children side by side (columns).
    #[default]
    Horizontal,
    /// Children stacked (rows).
    Vertical,
}

/// Requested size of one split child.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Size {
    /// Remaining space (default).
    #[default]
    Fill,
    /// Exact cells.
    Fixed(u16),
    /// Percentage of the container.
    Percent(u16),
}

/// One child of a `Split` node, with optional min/max constraints.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct SplitChild {
    pub size: Size,
    pub min: Option<u16>,
    pub max: Option<u16>,
    pub node: SceneNode,
}

/// Split container node.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct SplitNode {
    pub direction: SplitDirection,
    pub children: Vec<SplitChild>,
}
