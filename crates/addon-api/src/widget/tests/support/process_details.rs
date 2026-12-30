use crate::widget::ProcessDetails;

pub(super) fn processes() -> Vec<ProcessDetails> {
    vec![ProcessDetails {
        pid: 1000,
        io_read_bytes: 10_000,
        io_write_bytes: 20_000,
        read_syscalls: 100,
        write_syscalls: 200,
        priority: Some(20),
        nice: Some(0),
        affinity: Some(vec![0, 1]),
        security_context: Some("unconfined".to_string()),
        cgroup_memory_total: Some(8_000),
        cgroup_memory_rss: Some(4_000),
        network_rx_bytes: Some(1_000),
        network_tx_bytes: Some(2_000),
        thread_kind: Some("main".to_string()),
        open_files: vec!["/dev/null".to_string()],
        namespaces: vec!["mnt".to_string(), "pid".to_string()],
    }]
}
