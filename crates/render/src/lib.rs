pub mod bus;
pub mod layout;
pub mod registry;
pub mod window;

use std::sync::Arc;

use bus::{Bus, Envelope};
pub use layout::{LayoutState, RegionSizes};
pub use registry::{
    Align, Contribution, ItemDescriptor, ItemKind, Region, Registry, RegistryError, Section, Slot,
    UiRequest, ViewContainer, ViewDescriptor,
};

pub type EventHandler = Box<dyn Fn(&Envelope) + Send + Sync>;

/// Registers all use cases in the `render` crate and returns event handlers
/// plus a closure that runs the UI window loop on the main thread.
pub fn register(bus: Arc<dyn Bus>) -> (Vec<EventHandler>, Box<dyn FnOnce()>) {
    let (handler, run_ui) = window::register(bus);
    (vec![handler], run_ui)
}

/// Validates `registry` and opens the 7-region workspace
pub fn open_workspace(
    registry: Registry,
    layout: Option<LayoutState>,
    bus: Arc<dyn Bus>,
) -> Result<(Vec<EventHandler>, Box<dyn FnOnce()>), RegistryError> {
    registry.validate()?;
    let (handler, run_ui) =
        window::register_with_registry(registry, layout.unwrap_or_default(), bus);
    Ok((vec![handler], run_ui))
}
