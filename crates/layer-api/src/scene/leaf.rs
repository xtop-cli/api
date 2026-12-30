use serde::{Deserialize, Serialize};
use serde_json::Value;
use xtop_addon_api::widget::{Border, Dataset, Marker, Op};

use super::SceneStyle;

/// Gauge leaf node.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct GaugeNode {
    pub ratio: f64,
    pub label: Option<String>,
    pub style: Option<SceneStyle>,
    pub border: Option<Border>,
}

/// Bar leaf node.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct BarNode {
    pub ratio: f64,
    pub label: Option<String>,
    pub style: Option<SceneStyle>,
    pub border: Option<Border>,
}

/// Sparkline leaf node.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct SparklineNode {
    pub data: Vec<f64>,
    pub style: Option<SceneStyle>,
}

/// Line-chart leaf node (datasets are the widget-wire primitive).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ChartNode {
    pub datasets: Vec<Dataset>,
    pub x_bounds: Option<[f64; 2]>,
    pub y_bounds: Option<[f64; 2]>,
    pub border: Option<Border>,
    pub marker: Marker,
    pub style: Option<SceneStyle>,
}

/// Embedded native/addon widget by name.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct WidgetNode {
    pub name: String,
    pub options: Option<Value>,
}

/// Controlled `Draw` escape: versioned ops relative to the node rect, clipped
/// and capped by xtop; the same primitives as the widget wire.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct DrawNode {
    #[serde(default = "default_draw_version")]
    pub version: u32,
    pub ops: Vec<Op>,
}

fn default_draw_version() -> u32 {
    super::DRAW_OPS_VERSION
}

impl Default for DrawNode {
    fn default() -> Self {
        Self {
            version: super::DRAW_OPS_VERSION,
            ops: Vec::new(),
        }
    }
}
