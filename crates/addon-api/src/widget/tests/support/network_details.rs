use crate::widget::{NetworkDetails, Wireless};

pub(super) fn networks() -> Vec<NetworkDetails> {
    vec![NetworkDetails {
        name: "eth0".to_string(),
        mac: "00:11:22:33:44:55".to_string(),
        wireless: Some(Wireless {
            ssid: Some("fixture-wifi".to_string()),
            signal_dbm: Some(-42),
            link_quality: Some(70),
            frequency_mhz: Some(5180),
        }),
    }]
}
