use serde::{Deserialize, Serialize};

/// One routing table entry.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Route {
    pub destination: String,
    pub gateway: String,
    pub interface: String,
    pub metric: Option<u32>,
    pub prefix_length: Option<u8>,
    pub flags: u32,
}
