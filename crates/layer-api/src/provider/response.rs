use serde::{Deserialize, Serialize};
use serde_json::Value;

/// One JSON-line response from a runtime provider layer.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ProviderResponse {
    pub id: u64,
    pub result: Value,
    pub error: Option<String>,
}

impl ProviderResponse {
    /// Successful response.
    pub fn ok(id: u64, result: Value) -> Self {
        Self {
            id,
            result,
            error: None,
        }
    }

    /// Failed response.
    pub fn error(id: u64, error: impl Into<String>) -> Self {
        Self {
            id,
            result: Value::Null,
            error: Some(error.into()),
        }
    }

    /// Whether this response carries an error.
    pub fn is_error(&self) -> bool {
        self.error.is_some()
    }
}
