//! Generic runtime-provider bridge types (xfetch-style manifest bridge).

mod operation;
mod request;
mod response;
mod runtime;

pub use operation::ProviderOperation;
pub use request::ProviderRequest;
pub use response::ProviderResponse;
pub use runtime::{GuestDescriptor, GuestKind, GuestRuntime};

/// Current runtime-provider bridge protocol version.
pub const PROVIDER_PROTOCOL_VERSION: u32 = 1;
