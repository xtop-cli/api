use crate::{ProcessRequest, ProcessResponse};

#[test]
fn process_messages_use_line_delimited_json_fields() {
    let request = ProcessRequest::execute(7, serde_json::json!({"action": "refresh"}));
    assert_eq!(
        serde_json::to_string(&request).unwrap(),
        r#"{"id":7,"method":"execute","params":{"action":"refresh"}}"#
    );
    let decoded: ProcessRequest =
        serde_json::from_str(&serde_json::to_string(&request).unwrap()).unwrap();
    assert_eq!(decoded, request);
    assert_eq!(ProcessRequest::tick(1).method, "tick");
    assert_eq!(ProcessRequest::shutdown(2).method, "shutdown");

    let response = ProcessResponse::ok(7, serde_json::json!({"ok": true}));
    assert_eq!(
        serde_json::to_string(&response).unwrap(),
        r#"{"id":7,"result":{"ok":true},"error":null}"#
    );
    assert!(!response.is_error());

    let error = ProcessResponse::error(8, "boom");
    assert!(error.is_error());
    assert_eq!(error.result, None);
    assert_eq!(error.error.as_deref(), Some("boom"));
}
