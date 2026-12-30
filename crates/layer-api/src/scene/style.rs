use serde::{Deserialize, Serialize};

/// Theme role a scene node color resolves against.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ThemeColor {
    #[default]
    Foreground,
    Background,
    Accent,
    Dim,
    /// Palette slot `0..16`.
    Indexed(u8),
}

/// Style of a scene node using theme roles (no ANSI, no terminal access).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct SceneStyle {
    pub fg: Option<ThemeColor>,
    pub bg: Option<ThemeColor>,
    pub bold: bool,
    pub italic: bool,
    pub underlined: bool,
    pub dim: bool,
}

impl SceneStyle {
    /// Foreground color helper.
    pub fn fg(fg: ThemeColor) -> Self {
        Self {
            fg: Some(fg),
            ..Self::default()
        }
    }

    /// Whether no style attribute is set.
    pub fn is_empty(&self) -> bool {
        self.fg.is_none()
            && self.bg.is_none()
            && !self.bold
            && !self.italic
            && !self.underlined
            && !self.dim
    }
}
