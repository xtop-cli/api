//! Layer manifest (`xtop-layer.json`) model and validation.

mod limits;
mod model;
mod runtime;
mod validate;

pub use limits::LayerLimits;
pub use model::LayerManifest;
pub use runtime::LayerRuntime;

/// Current layer manifest schema version.
pub const LAYER_MANIFEST_VERSION: u32 = 1;

/// Current layer JSON-line protocol version.
pub const LAYER_PROTOCOL_VERSION: u32 = 1;

/// Fixed `kind` value of a layer manifest.
pub const LAYER_KIND: &str = "layer";
