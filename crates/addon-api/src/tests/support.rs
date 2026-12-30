use crate::{AddonKind, AddonManifest, AddonProtocol, ADDON_SCHEMA};

pub(super) fn sample(protocol: AddonProtocol, entrypoint: Option<&str>) -> AddonManifest {
    AddonManifest {
        schema: ADDON_SCHEMA,
        id: "sample".to_string(),
        name: "Sample".to_string(),
        version: "1.2.3".to_string(),
        kind: AddonKind::Plugin,
        protocol,
        entrypoint: entrypoint.map(str::to_string),
        description: Some("sample addon".to_string()),
        capabilities: vec!["read-system".to_string()],
    }
}
