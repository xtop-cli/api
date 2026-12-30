use crate::widget::*;

#[test]
fn manifest_defaults_are_guest_friendly() {
    let manifest: Manifest = serde_json::from_str(r#"{"name":"tiny"}"#).unwrap();
    assert_eq!(manifest.max_processes, 50);
    assert!(manifest.api.is_empty());
    assert_eq!(Manifest::default().api, ABI_VERSION);
}

#[test]
fn legacy_process_environ_field_is_ignored() {
    let json = serde_json::json!({
        "pid": 7,
        "name": "legacy",
        "cpu_usage": 1.0,
        "memory": 2,
        "user_id": "1000",
        "state": "Sleeping",
        "cmd": "legacy",
        "exe_path": "/usr/bin/legacy",
        "parent_pid": 1,
        "cmd_full": ["legacy"],
        "start_time": 10,
        "run_time": 20,
        "effective_user_id": "1000",
        "group_id": "1000",
        "cwd": "/",
        "thread_count": 1,
        "open_files": 3,
        "open_files_limit": 1024,
        "disk_total_read_bytes": 0,
        "disk_total_write_bytes": 0,
        "environ": ["SECRET=leak"],
        "session_id": 2
    });
    let process: Process = serde_json::from_value(json).unwrap();
    assert_eq!(process.pid, 7);
    let wire = serde_json::to_value(&process).unwrap();
    assert!(wire.get("environ").is_none());
}
