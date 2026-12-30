use crate::widget::Details;

use super::disk_details::disks;
use super::memory_details::memory;
use super::network_details::networks;
use super::process_details::processes;
use super::route_details::routes;

/// Details portion of the golden state.
pub fn details() -> Details {
    Details {
        memory: Some(memory()),
        disks: disks(),
        networks: networks(),
        processes: processes(),
        routes: routes(),
        dns_servers: vec!["192.0.2.53".to_string(), "2001:db8::53".to_string()],
    }
}
