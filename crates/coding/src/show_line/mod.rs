pub mod contract;
pub mod events;
pub mod service;
pub mod ui;

#[cfg(test)]
mod tests;

use std::sync::Arc;

use render::{Registry, RegistryError};

use crate::bus::{Bus, Envelope};

/// Registers `show_line` UI contributions into `Registry`.
pub fn register_ui(registry: &mut Registry) -> Result<(), RegistryError> {
    ui::register_ui(registry)
}

/// Registers the `show_line` use case onto the event bus.
pub fn register(bus: Arc<dyn Bus>) -> Box<dyn Fn(&Envelope) + Send + Sync> {
    events::wire(bus)
}
