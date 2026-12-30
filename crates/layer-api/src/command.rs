use serde::{Deserialize, Serialize};

/// One CLI command (or subcommand group) advertised by a layer.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct LayerCommand {
    /// Command word below the layer name (`xtop <layer> <name>`).
    pub name: String,
    /// Short description used by `--help`.
    pub description: String,
    /// Usage line shown in help.
    pub usage: String,
    /// Flags accepted by this command; every command has its own `--help`.
    pub flags: Vec<LayerFlag>,
    /// Nested subcommands with their own help.
    pub subcommands: Vec<LayerCommand>,
}

/// One flag of a layer command.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct LayerFlag {
    /// Canonical long name without leading dashes.
    pub name: String,
    /// Optional short letter without leading dash.
    pub short: Option<String>,
    /// Description shown in help.
    pub description: String,
    /// Whether the flag consumes a value argument.
    pub takes_value: bool,
    /// Placeholder for the value in help (`<name>`).
    pub value_name: Option<String>,
}

impl LayerCommand {
    /// Find a direct subcommand by name.
    pub fn subcommand(&self, name: &str) -> Option<&LayerCommand> {
        self.subcommands.iter().find(|cmd| cmd.name == name)
    }
}

impl LayerFlag {
    /// Long flag spelling (`--name`).
    pub fn long(&self) -> String {
        format!("--{}", self.name)
    }
}
