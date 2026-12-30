use crate::widget::{
    Battery, Cpu, Disk, DiskIo, Gpu, Load, Memory, Network, SinfInfo, Snapshot, Swap,
};

use super::details::details;
use super::snapshot_process::processes;

/// Snapshot portion of the golden state.
pub fn snapshot() -> Snapshot {
    Snapshot {
        cpus: vec![Cpu {
            name: "cpu0".to_string(),
            usage: 42.5,
            cpu_id: 0,
            frequency: 3600,
            governor: "schedutil".to_string(),
            temp_c: Some(55.5),
        }],
        memory: Memory {
            total: 16_000,
            used: 8_000,
            available: 7_500,
            free: 6_000,
            percent: 50.0,
        },
        swap: Swap {
            total: 2_000,
            used: 500,
            free: 1_500,
            percent: 25.0,
        },
        disks: vec![Disk {
            mount_point: "/".to_string(),
            total_space: 500_000,
            available_space: 200_000,
            used_space: 300_000,
            percent: 60.0,
            file_system: "ext4".to_string(),
            mount_options: "rw,relatime".to_string(),
        }],
        networks: vec![Network {
            name: "eth0".to_string(),
            received: 1_000,
            transmitted: 2_000,
            rx_speed: 12.5,
            tx_speed: 7.5,
            ip: vec!["192.0.2.10".to_string(), "2001:db8::1".to_string()],
        }],
        processes: processes(),
        load: Load {
            one: 0.5,
            five: 0.4,
            fifteen: 0.3,
        },
        uptime: 123_456,
        cpu_temp: 55.5,
        disk_io: vec![DiskIo {
            name: "nvme0n1".to_string(),
            read_bytes: 1_000,
            write_bytes: 2_000,
            read_speed: 3.5,
            write_speed: 4.5,
        }],
        batteries: vec![Battery {
            name: "BAT0".to_string(),
            percentage: 77.5,
            state: "Discharging".to_string(),
            time_to_full: Some(3600),
            time_to_empty: Some(7200),
            health: 95.0,
            cycle_count: Some(120),
        }],
        gpus: vec![Gpu {
            name: "GPU0".to_string(),
            usage: 30.0,
            temperature: 48.5,
            memory_total: 8_000,
            memory_used: 2_000,
        }],
        sys: SinfInfo {
            hostname: "fixture-host".to_string(),
            os_version: "Arch Linux".to_string(),
            kernel: "6.12.0".to_string(),
            desktop_env: "Hyprland".to_string(),
            shell: "zsh".to_string(),
            cpu_model: Some("Fixture CPU".to_string()),
            package_power_w: Some(15.5),
        },
        details: details(),
    }
}
