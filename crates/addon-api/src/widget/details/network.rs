use serde::{Deserialize, Serialize};

/// MAC and wireless details for one interface.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct NetworkDetails {
    pub name: String,
    pub mac: String,
    pub wireless: Option<Wireless>,
}

/// Wireless link details.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Wireless {
    pub ssid: Option<String>,
    pub signal_dbm: Option<i32>,
    pub link_quality: Option<u8>,
    pub frequency_mhz: Option<u32>,
}
