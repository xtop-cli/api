//! Protocol-only addon contract for xtop.
//!
//! This crate owns the shared data model, addon manifests/kinds/protocols,
//! `process_json_v1` request/response, effect frame patches and the widget
//! wire types. It contains no host traits or renderer interfaces: native
//! host integration lives in the kernel, external addons and layers speak
//! these JSON/serde types across the process boundary.

#![forbid(unsafe_code)]

pub mod model;
pub mod widget;

mod effect;
mod kind;
mod manifest;
mod process;
mod protocol;

#[cfg(test)]
mod tests;

pub use effect::{EffectCell, EffectColor, EffectFrame, EffectPatch};
pub use kind::AddonKind;
pub use manifest::AddonManifest;
pub use model::*;
pub use process::{ProcessRequest, ProcessResponse};
pub use protocol::AddonProtocol;

/// Current addon manifest schema version.
pub const ADDON_SCHEMA: u32 = 1;

/// Alias for [`ADDON_SCHEMA`].
pub const SCHEMA: u32 = ADDON_SCHEMA;
