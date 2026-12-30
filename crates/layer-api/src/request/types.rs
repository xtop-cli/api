use serde::{Deserialize, Serialize};

/// Operations a layer host can request.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum LayerOperation {
    /// Return metadata/actions/config/commands.
    Describe,
    /// Render a scene for the current snapshot/size/state/config.
    Render,
    /// Run a layer command or declared action.
    #[default]
    Command,
    /// Stop the persistent layer process cleanly.
    Shutdown,
}

impl LayerOperation {
    /// Stable wire label.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Describe => "describe",
            Self::Render => "render",
            Self::Command => "command",
            Self::Shutdown => "shutdown",
        }
    }
}

/// Terminal size passed to a render request.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Size {
    pub width: u16,
    pub height: u16,
}

impl Size {
    /// Construct a size.
    pub const fn new(width: u16, height: u16) -> Self {
        Self { width, height }
    }
}

/// Core-supplied admin metadata for describe requests.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct AdminInfo {
    pub name: String,
    pub version: String,
    pub description: String,
}
