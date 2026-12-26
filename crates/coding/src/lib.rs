pub mod project;
pub mod show_line;

use std::sync::Arc;

use contracts::{Bus, EventHandler, Registry, RegistryError};

/// Registers all UI contributions from `coding` into the shared `Registry`.
pub fn register_ui(registry: &mut Registry) -> Result<(), RegistryError> {
    project::register_ui(registry)?;
    show_line::register_ui(registry)
}

/// Registers all use cases in the `coding` crate and returns their event handlers.
pub fn register(bus: Arc<dyn Bus>) -> Vec<EventHandler> {
    vec![project::register(bus.clone()), show_line::register(bus)]
}
