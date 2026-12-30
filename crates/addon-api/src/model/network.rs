//! Network interface, route and wireless data.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct NetworkInfo {
    pub name: String,
    pub received: u64,
    pub transmitted: u64,
    pub rx_speed: f64,
    pub tx_speed: f64,
    pub ip: Vec<String>,
    pub rx_packets: u64,
    pub tx_packets: u64,
    pub rx_errors: u64,
    pub tx_errors: u64,
    pub rx_dropped: u64,
    pub tx_dropped: u64,
    pub multicast_rx: u64,
    pub multicast_tx: u64,
    pub collisions: u64,
    pub mtu: u64,
    pub link_speed_bps: Option<u64>,
}

/// One system route.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct RouteInfo {
    pub destination: String,
    pub gateway: String,
    pub interface: String,
    pub metric: Option<u32>,
    pub prefix_length: Option<u8>,
    pub flags: u32,
}

/// Extended details for one network interface.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct NetworkDetails {
    pub name: String,
    pub mac: String,
    pub wireless: Option<WirelessInfo>,
    pub operational_state: String,
    pub carrier: Option<bool>,
    pub duplex: Option<String>,
    pub carrier_changes: Option<u64>,
}

/// Wireless interface data (SSID, signal, quality, frequency).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct WirelessInfo {
    pub ssid: Option<String>,
    pub signal_dbm: Option<i32>,
    pub link_quality: Option<u8>,
    pub frequency_mhz: Option<u32>,
}
