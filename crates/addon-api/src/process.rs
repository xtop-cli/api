//! Line-delimited JSON process protocol (`process_json_v1`).

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// One request sent to a process addon.
///
/// The host writes exactly one request per line and reads exactly one response
/// per line from the addon's stdin/stdout.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProcessRequest {
    /// Correlates the response with this request.
    pub id: u64,
    /// Method name (`tick`, `execute`, `frame`, `shutdown`, ...).
    pub method: String,
    /// Method parameters; `null` when the method takes none.
    #[serde(default)]
    pub params: Value,
}

impl ProcessRequest {
    /// Build a request with the given correlation id, method and parameters.
    pub fn new(id: u64, method: impl Into<String>, params: Value) -> Self {
        Self {
            id,
            method: method.into(),
            params,
        }
    }

    /// Build the shutdown request sent before the host kills the child.
    pub fn shutdown(id: u64) -> Self {
        Self::new(id, "shutdown", Value::Null)
    }
}

/// One response produced by a process addon.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProcessResponse {
    /// Correlation id copied from the request.
    pub id: u64,
    /// Method result; `null` or absent on error.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result: Option<Value>,
    /// Human-readable error; the host treats it as a failed request.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{ProcessRequest, ProcessResponse};

    #[test]
    fn requests_serialize_one_object_per_line() {
        let request = ProcessRequest::new(7, "execute", json!({"action": "ping"}));
        assert_eq!(
            serde_json::to_string(&request).unwrap(),
            r#"{"id":7,"method":"execute","params":{"action":"ping"}}"#
        );

        let shutdown = ProcessRequest::shutdown(8);
        assert_eq!(
            serde_json::to_string(&shutdown).unwrap(),
            r#"{"id":8,"method":"shutdown","params":null}"#
        );
    }

    #[test]
    fn responses_carry_a_result_or_an_error() {
        let response: ProcessResponse =
            serde_json::from_str(r#"{"id":1,"result":{"pong":true}}"#).unwrap();
        assert_eq!(response.id, 1);
        assert_eq!(response.result, Some(json!({"pong": true})));
        assert!(response.error.is_none());

        let response: ProcessResponse = serde_json::from_str(r#"{"id":2,"error":"boom"}"#).unwrap();
        assert_eq!(response.error.as_deref(), Some("boom"));
        assert!(response.result.is_none());
    }
}
