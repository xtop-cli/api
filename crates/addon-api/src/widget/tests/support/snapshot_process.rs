use crate::widget::Process;

pub(super) fn processes() -> Vec<Process> {
    vec![Process {
        pid: 1000,
        name: "fixture".to_string(),
        cpu_usage: 12.25,
        memory: 4_096,
        user_id: Some("1000".to_string()),
        state: "Sleeping".to_string(),
        cmd: "fixture --run".to_string(),
        exe_path: Some("/usr/bin/fixture".to_string()),
        parent_pid: Some(1),
        cmd_full: vec!["fixture".to_string(), "--run".to_string()],
        start_time: 1_699_999_000,
        run_time: 1000,
        effective_user_id: Some("1000".to_string()),
        group_id: Some("1000".to_string()),
        cwd: Some("/home/fixture".to_string()),
        thread_count: 4,
        open_files: 12,
        open_files_limit: 1024,
        disk_total_read_bytes: 10_000,
        disk_total_write_bytes: 20_000,
        session_id: Some(2),
    }]
}
