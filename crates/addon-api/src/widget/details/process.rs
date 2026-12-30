use serde::{Deserialize, Serialize};

/// Per-process extended details.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ProcessDetails {
    pub pid: u32,
    pub io_read_bytes: u64,
    pub io_write_bytes: u64,
    pub read_syscalls: u64,
    pub write_syscalls: u64,
    pub priority: Option<i32>,
    pub nice: Option<i32>,
    pub affinity: Option<Vec<usize>>,
    pub security_context: Option<String>,
    pub cgroup_memory_total: Option<u64>,
    pub cgroup_memory_rss: Option<u64>,
    pub network_rx_bytes: Option<u64>,
    pub network_tx_bytes: Option<u64>,
    pub thread_kind: Option<String>,
    pub open_files: Vec<String>,
    pub namespaces: Vec<String>,
}
