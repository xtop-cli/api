use std::collections::BTreeSet;

use super::{model::LayerManifest, LAYER_KIND, LAYER_MANIFEST_VERSION};

impl LayerManifest {
    /// Validate schema version, identity, entrypoint and decl collisions.
    pub fn validate(&self) -> Result<(), String> {
        if self.manifest_version != LAYER_MANIFEST_VERSION {
            return Err(format!(
                "unsupported layer manifest_version {} (expected {})",
                self.manifest_version, LAYER_MANIFEST_VERSION
            ));
        }
        if self.kind != LAYER_KIND {
            return Err(format!(
                "layer kind must be '{LAYER_KIND}', got '{}'",
                self.kind
            ));
        }
        for (label, value) in [("name", &self.name), ("version", &self.version)] {
            if value.trim().is_empty() {
                return Err(format!("layer {label} must not be empty"));
            }
        }
        let entry = self.entry.as_deref().unwrap_or_default();
        if entry.trim().is_empty() {
            return Err("layer entry must not be empty".to_string());
        }
        if self.limits.render_timeout_ms == 0 {
            return Err("layer limits.render_timeout_ms must be > 0".to_string());
        }
        if self.runtime == super::LayerRuntime::Wasm && !self.provides.is_empty() {
            return Err("wasm layers cannot declare provides".to_string());
        }
        if self.provides.iter().any(|item| item.trim().is_empty()) {
            return Err("provides entries must not be empty".to_string());
        }
        validate_commands(&self.commands)?;
        validate_actions(self)?;
        validate_config(self)?;
        if let Some(runtime) = &self.guest_runtime {
            runtime.validate()?;
        }
        Ok(())
    }
}

fn validate_commands(commands: &[super::super::LayerCommand]) -> Result<(), String> {
    let mut names = BTreeSet::new();
    for command in commands {
        if command.name.trim().is_empty() {
            return Err("layer command name must not be empty".to_string());
        }
        if !names.insert(command.name.clone()) {
            return Err(format!("duplicate layer command '{}'", command.name));
        }
        validate_commands(&command.subcommands)?;
    }
    Ok(())
}

fn validate_actions(layer: &LayerManifest) -> Result<(), String> {
    let mut ids = BTreeSet::new();
    for action in &layer.actions {
        if action.id.trim().is_empty() {
            return Err("layer action id must not be empty".to_string());
        }
        if !ids.insert(action.id.clone()) {
            return Err(format!("duplicate layer action '{}'", action.id));
        }
    }
    Ok(())
}

fn validate_config(layer: &LayerManifest) -> Result<(), String> {
    let mut keys = BTreeSet::new();
    for field in &layer.config.fields {
        if field.key.trim().is_empty() {
            return Err("layer config field key must not be empty".to_string());
        }
        if !keys.insert(field.key.clone()) {
            return Err(format!("duplicate layer config field '{}'", field.key));
        }
    }
    Ok(())
}
