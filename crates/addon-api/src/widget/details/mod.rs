//! Extended platform details carried on a widget snapshot.

mod container;
mod disk;
mod memory;
mod network;
mod process;
mod route;

pub use container::Details;
pub use disk::{DiskDetails, DiskHealth, Partition};
pub use memory::{MemoryDetails, PressureSample, ZramInfo};
pub use network::{NetworkDetails, Wireless};
pub use process::ProcessDetails;
pub use route::Route;
