pub mod contract;
pub mod events;
pub mod service;
pub mod ui;

#[cfg(test)]
mod tests;

use std::sync::Arc;

use contracts::{Bus, Envelope};
use ui_api::{Registry, RegistryError};

/// Registers `project` UI contributions into `Registry`.
pub fn register_ui(registry: &mut Registry) -> Result<(), RegistryError> {
    ui::register_ui(registry)
}

/// Registers the `project` use case onto the event bus.
pub fn register(bus: Arc<dyn Bus>) -> Box<dyn Fn(&Envelope) + Send + Sync> {
    events::wire(bus)
}
