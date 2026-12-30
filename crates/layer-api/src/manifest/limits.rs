use serde::{Deserialize, Serialize};

/// Resource and timeout limits declared by a layer.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct LayerLimits {
    /// Short render timeout: a slow render never stalls the TUI.
    pub render_timeout_ms: u64,
    /// Timeout for describe requests.
    pub describe_timeout_ms: u64,
    /// Timeout for CLI command requests.
    pub command_timeout_ms: u64,
    /// Memory cap for WASM providers (advisory for native layers).
    pub memory_mb: u64,
    /// Output cap in KiB for command responses.
    pub output_kb: u64,
    /// Maximum scene nodes per render response.
    pub max_scene_nodes: usize,
    /// Maximum `Draw` ops per draw node.
    pub max_draw_ops: usize,
}

impl Default for LayerLimits {
    fn default() -> Self {
        Self {
            render_timeout_ms: 80,
            describe_timeout_ms: 5_000,
            command_timeout_ms: 30_000,
            memory_mb: 64,
            output_kb: 128,
            max_scene_nodes: 1_024,
            max_draw_ops: 2_048,
        }
    }
}
