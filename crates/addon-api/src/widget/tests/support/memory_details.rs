use crate::widget::{MemoryDetails, PressureSample, ZramInfo};

pub(super) fn memory() -> MemoryDetails {
    MemoryDetails {
        buffers: 100,
        cached: 200,
        shared: 300,
        slab_reclaimable: 400,
        cpu_pressure: Some(PressureSample {
            avg10: 0.1,
            avg60: 0.2,
            avg300: 0.3,
        }),
        memory_pressure: Some(PressureSample {
            avg10: 1.1,
            avg60: 1.2,
            avg300: 1.3,
        }),
        io_pressure: Some(PressureSample {
            avg10: 2.1,
            avg60: 2.2,
            avg300: 2.3,
        }),
        zram: vec![ZramInfo {
            name: "zram0".to_string(),
            disk_size: 4096,
            orig_data_size: 2048,
            compr_data_size: 1024,
            mem_used: 512,
            algorithm: Some("zstd".to_string()),
        }],
        numa_nodes: 1,
    }
}
