use serde::{Deserialize, Serialize};

/// Inode, health and partition details for one mount.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DiskDetails {
    pub mount_point: String,
    pub kind: String,
    pub inodes_total: Option<u64>,
    pub inodes_free: Option<u64>,
    pub inodes_percent: Option<f64>,
    pub health: Option<DiskHealth>,
    pub partitions: Vec<Partition>,
}

/// SMART-style disk health.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DiskHealth {
    pub healthy: Option<bool>,
    pub temperature_c: Option<f32>,
    pub wear_level_percent: Option<f32>,
    pub power_on_hours: Option<u64>,
    pub reallocated_sectors: Option<u64>,
    pub pending_sectors: Option<u64>,
    pub media_errors: Option<u64>,
    pub model: Option<String>,
    pub serial: Option<String>,
    pub firmware: Option<String>,
}

/// One disk partition.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Partition {
    pub name: String,
    pub device: String,
    pub parent: Option<String>,
    pub number: Option<u32>,
    pub size_bytes: u64,
    pub read_only: bool,
    pub mount_point: Option<String>,
    pub file_system: Option<String>,
    pub mount_options: Vec<String>,
}
