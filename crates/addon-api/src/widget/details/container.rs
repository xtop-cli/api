use serde::{Deserialize, Serialize};

use super::{DiskDetails, MemoryDetails, NetworkDetails, ProcessDetails, Route};

/// Extended platform details container.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Details {
    pub memory: Option<MemoryDetails>,
    pub disks: Vec<DiskDetails>,
    pub networks: Vec<NetworkDetails>,
    pub processes: Vec<ProcessDetails>,
    pub routes: Vec<Route>,
    pub dns_servers: Vec<String>,
}
