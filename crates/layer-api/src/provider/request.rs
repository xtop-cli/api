use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{GuestDescriptor, ProviderOperation, PROVIDER_PROTOCOL_VERSION};

fn default_provider_version() -> u32 {
    PROVIDER_PROTOCOL_VERSION
}

/// One JSON-line request sent to a runtime provider layer.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct ProviderRequest {
    #[serde(default = "default_provider_version")]
    pub version: u32,
    pub id: u64,
    pub operation: ProviderOperation,
    /// Guest descriptor for `execute`/`describe`/detection operations.
    pub guest: Option<GuestDescriptor>,
    /// Operation/method name forwarded to the guest.
    pub method: String,
    /// Parameters forwarded to the guest (`Value::Null` when unused).
    pub params: Value,
    pub path: Option<String>,
    pub source: Option<String>,
    pub repo: Option<String>,
    pub sha256: Option<String>,
    pub destination: Option<String>,
}

impl Default for ProviderRequest {
    fn default() -> Self {
        Self {
            version: default_provider_version(),
            id: 0,
            operation: ProviderOperation::Detect,
            guest: None,
            method: String::new(),
            params: Value::Null,
            path: None,
            source: None,
            repo: None,
            sha256: None,
            destination: None,
        }
    }
}

impl ProviderRequest {
    /// Build a request for `operation` with an explicit id.
    pub fn new(id: u64, operation: ProviderOperation) -> Self {
        Self {
            id,
            operation,
            ..Self::default()
        }
    }
}
