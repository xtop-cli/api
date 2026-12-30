use serde::{Deserialize, Serialize};

/// Current xtop theme visible to a layer.
///
/// Scene nodes use theme roles so layers follow the active xtop theme; layers
/// that draw with the raw `Draw` escape also receive the resolved colors.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct LayerTheme {
    pub name: String,
    pub background: [u8; 3],
    pub foreground: [u8; 3],
    pub accent: [u8; 3],
    pub dim: [u8; 3],
    pub palette: [[u8; 3]; 16],
}

impl Default for LayerTheme {
    fn default() -> Self {
        Self {
            name: String::new(),
            background: [0, 0, 0],
            foreground: [255, 255, 255],
            accent: [90, 212, 230],
            dim: [128, 128, 128],
            palette: [[0; 3]; 16],
        }
    }
}

impl LayerTheme {
    /// Resolve a scene theme color to RGB using the active theme.
    pub fn resolve(&self, color: super::scene::ThemeColor) -> [u8; 3] {
        use super::scene::ThemeColor;
        match color {
            ThemeColor::Background => self.background,
            ThemeColor::Foreground => self.foreground,
            ThemeColor::Accent => self.accent,
            ThemeColor::Dim => self.dim,
            ThemeColor::Indexed(index) => self
                .palette
                .get(index as usize)
                .copied()
                .unwrap_or(self.foreground),
        }
    }
}
