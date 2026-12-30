use serde::{Deserialize, Serialize};

/// Memory breakdown, pressure and zram details.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MemoryDetails {
    pub buffers: u64,
    pub cached: u64,
    pub shared: u64,
    pub slab_reclaimable: u64,
    pub cpu_pressure: Option<PressureSample>,
    pub memory_pressure: Option<PressureSample>,
    pub io_pressure: Option<PressureSample>,
    pub zram: Vec<ZramInfo>,
    pub numa_nodes: usize,
}

/// One PSI pressure sample.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
pub struct PressureSample {
    pub avg10: f32,
    pub avg60: f32,
    pub avg300: f32,
}

/// One zram device.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ZramInfo {
    pub name: String,
    pub disk_size: u64,
    pub orig_data_size: u64,
    pub compr_data_size: u64,
    pub mem_used: u64,
    pub algorithm: Option<String>,
}
