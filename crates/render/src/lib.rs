pub mod layout;
pub mod window;

use std::sync::Arc;

use contracts::{Bus, EventHandler};
use ui_api::{LayoutState, Registry, RegistryError};

/// Registers all use cases in the `render` crate and returns event handlers
/// plus a closure that runs the UI window loop on the main thread.
pub fn register(bus: Arc<dyn Bus>) -> (Vec<EventHandler>, Box<dyn FnOnce()>) {
    let (handler, run_ui) = window::register(bus);
    (vec![handler], run_ui)
}

/// Validates `registry` and opens the 7-region workspace per `note/2_render.md`.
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
