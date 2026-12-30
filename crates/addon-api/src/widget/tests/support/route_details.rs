use crate::widget::Route;

pub(super) fn routes() -> Vec<Route> {
    vec![Route {
        destination: "0.0.0.0/0".to_string(),
        gateway: "192.0.2.1".to_string(),
        interface: "eth0".to_string(),
        metric: Some(100),
        prefix_length: Some(0),
        flags: 3,
    }]
}
