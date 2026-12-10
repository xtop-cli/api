//! `xtop-addon-api` - shared runtime addon protocol for xtop.
//!
//! Runtime addons are directories installed under the kernel config root:
//!
//! ```text
//! ~/.config/xtop/<kind>/<id>/manifest.json
//! ```
//!
//! The manifest declares the addon identity, its [`AddonKind`] and the
//! [`AddonProtocol`] used to host it. This crate defines the on-disk manifest
//! contract and the wire types exchanged with `process_json_v1` addons.
//!
//! The crate never depends on the kernel, so addon authors can consume it
//! standalone.

mod effect;
mod kind;
mod manifest;
mod process;

pub use effect::{EffectCell, EffectColor, EffectFrame, EffectPatch};
pub use kind::{AddonKind, AddonProtocol};
pub use manifest::{AddonManifest, MANIFEST_SCHEMA};
pub use process::{ProcessRequest, ProcessResponse};
