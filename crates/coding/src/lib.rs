pub mod bus;
pub mod show_line;

use std::sync::Arc;

use bus::{Bus, Envelope};
use render::{Registry, RegistryError};

pub type EventHandler = Box<dyn Fn(&Envelope) + Send + Sync>;

/// Registers all UI contributions from `coding` into the shared `Registry`.
pub fn register_ui(registry: &mut Registry) -> Result<(), RegistryError> {
    show_line::register_ui(registry)
}

/// Registers all use cases in the `coding` crate and returns their event handlers.
pub fn register(bus: Arc<dyn Bus>) -> Vec<EventHandler> {
    vec![show_line::register(bus)]
}
