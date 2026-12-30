use serde::{Deserialize, Serialize};
use xtop_addon_api::widget::Align;

use crate::state::SortState;

use super::split::Size;
use super::style::SceneStyle;

/// Table column header and sizing hints.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct TableColumn {
    pub title: String,
    pub width: Option<Size>,
    pub align: Align,
}

/// One table cell, optionally styled with a theme role.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct TableCell {
    pub text: String,
    pub style: Option<SceneStyle>,
}

/// One table row.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct TableRow {
    pub cells: Vec<TableCell>,
}

impl TableRow {
    /// Build a plain row from string cells.
    pub fn plain<I, S>(cells: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        Self {
            cells: cells
                .into_iter()
                .map(|text| TableCell {
                    text: text.into(),
                    style: None,
                })
                .collect(),
        }
    }
}

/// Generic table node.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct TableNode {
    pub columns: Vec<TableColumn>,
    pub rows: Vec<TableRow>,
    pub selected: Option<usize>,
    pub style: Option<SceneStyle>,
}

/// Process columns xtop can render natively from the request snapshot.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProcessColumn {
    Pid,
    Name,
    User,
    Cpu,
    Memory,
    State,
    Command,
    Threads,
    Spark,
}

/// Native process table referencing snapshot rows by pid.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ProcessTableNode {
    pub title: Option<String>,
    /// `None` renders all snapshot rows; `Some` filters to these pids.
    pub pids: Option<Vec<u32>>,
    pub columns: Vec<ProcessColumn>,
    pub sort: Option<SortState>,
    pub selected_pid: Option<u32>,
    pub limit: Option<usize>,
}
