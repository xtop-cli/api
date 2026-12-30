use crate::widget::{DiskDetails, DiskHealth, Partition};

pub(super) fn disks() -> Vec<DiskDetails> {
    vec![DiskDetails {
        mount_point: "/".to_string(),
        kind: "physical".to_string(),
        inodes_total: Some(1_000_000),
        inodes_free: Some(400_000),
        inodes_percent: Some(60.0),
        health: Some(DiskHealth {
            healthy: Some(true),
            temperature_c: Some(40.0),
            wear_level_percent: Some(3.0),
            power_on_hours: Some(1000),
            reallocated_sectors: Some(0),
            pending_sectors: Some(0),
            media_errors: Some(0),
            model: Some("Fixture SSD".to_string()),
            serial: Some("SN-0001".to_string()),
            firmware: Some("1.0".to_string()),
        }),
        partitions: vec![Partition {
            name: "nvme0n1p1".to_string(),
            device: "/dev/nvme0n1p1".to_string(),
            parent: Some("nvme0n1".to_string()),
            number: Some(1),
            size_bytes: 500_000,
            read_only: false,
            mount_point: Some("/".to_string()),
            file_system: Some("ext4".to_string()),
            mount_options: vec!["rw".to_string(), "relatime".to_string()],
        }],
    }]
}
