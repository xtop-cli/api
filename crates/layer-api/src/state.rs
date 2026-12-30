use serde::{Deserialize, Serialize};

/// A piece of host UI state a layer declares it wants to receive.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LayerStateField {
    Focus,
    Selection,
    Search,
    Sort,
    Fullscreen,
}

/// Active sort column and direction.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct SortState {
    pub column: String,
    pub descending: bool,
}

/// Host state passed to a layer on every render.
///
/// Each layer owns and ensures its own state while active; xtop maintains
/// the fields the layer declares in its manifest/description and passes the
/// declared subset on each request.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct LayerState {
    pub focus: Option<String>,
    pub selection: Option<String>,
    pub search: String,
    pub sort: Option<SortState>,
    pub fullscreen: Option<String>,
}

impl LayerState {
    /// Copy only the fields declared by the layer; undeclared fields are reset.
    pub fn retain_declared(&self, fields: &[LayerStateField]) -> Self {
        let has = |field| fields.contains(&field);
        Self {
            focus: has(LayerStateField::Focus)
                .then(|| self.focus.clone())
                .flatten(),
            selection: has(LayerStateField::Selection)
                .then(|| self.selection.clone())
                .flatten(),
            search: if has(LayerStateField::Search) {
                self.search.clone()
            } else {
                String::new()
            },
            sort: has(LayerStateField::Sort)
                .then(|| self.sort.clone())
                .flatten(),
            fullscreen: has(LayerStateField::Fullscreen)
                .then(|| self.fullscreen.clone())
                .flatten(),
        }
    }
}
