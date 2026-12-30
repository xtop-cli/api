//! Protocol-only contract for xtop layers.
//!
//! A layer is a persistent process (native binary or WASM guest served by a
//! runtime provider) that speaks line-delimited JSON with the kernel:
//! `describe`, `render`, `command` and `shutdown`. This crate owns the layer
//! manifest, scene tree, `Draw` escape ops, actions, state/config schemas,
//! request/response wire types and the generic runtime-provider bridge types.
//! It depends on `xtop-addon-api` for the shared system data model.

#![forbid(unsafe_code)]

pub mod scene;

mod action;
mod command;
mod config;
mod description;
mod manifest;
mod provider;
mod request;
mod response;
mod state;
mod theme;

#[cfg(test)]
mod tests;

pub use action::LayerAction;
pub use command::{LayerCommand, LayerFlag};
pub use config::{ConfigField, ConfigKind, ConfigSchema};
pub use description::LayerDescription;
pub use manifest::{
    LayerLimits, LayerManifest, LayerRuntime, LAYER_KIND, LAYER_MANIFEST_VERSION,
    LAYER_PROTOCOL_VERSION,
};
pub use provider::{
    GuestDescriptor, GuestKind, GuestRuntime, ProviderOperation, ProviderRequest, ProviderResponse,
    PROVIDER_PROTOCOL_VERSION,
};
pub use request::{AdminInfo, LayerOperation, LayerRequest, Size};
pub use response::LayerResponse;
pub use state::{LayerState, LayerStateField, SortState};
pub use theme::LayerTheme;
