use serde::{Deserialize, Serialize};

use super::leaf::{BarNode, ChartNode, DrawNode, GaugeNode, SparklineNode, WidgetNode};
use super::panel::PanelNode;
use super::split::SplitNode;
use super::table::{ProcessTableNode, TableNode};
use super::text::TextNode;

/// One node of a declarative layer scene.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum SceneNode {
    Split(SplitNode),
    Panel(PanelNode),
    Text(TextNode),
    Gauge(GaugeNode),
    Bar(BarNode),
    Sparkline(SparklineNode),
    Chart(ChartNode),
    Table(TableNode),
    ProcessTable(ProcessTableNode),
    Widget(WidgetNode),
    Draw(DrawNode),
}

impl Default for SceneNode {
    fn default() -> Self {
        Self::Text(TextNode::default())
    }
}
