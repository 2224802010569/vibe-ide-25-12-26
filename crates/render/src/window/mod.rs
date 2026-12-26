pub mod contract;
pub mod events;
pub mod service;
pub mod ui;

#[cfg(test)]
mod tests;

use std::sync::Arc;

use crate::bus::{Bus, Envelope};
use crate::layout::LayoutState;
use crate::registry::Registry;

/// Registers the `window` use case onto the event bus and returns the UI runner.
pub fn register(bus: Arc<dyn Bus>) -> (Box<dyn Fn(&Envelope) + Send + Sync>, Box<dyn FnOnce()>) {
    events::wire(bus)
}

/// Registers the `window` use case with a `Registry` and `LayoutState`.
pub fn register_with_registry(
    registry: Registry,
    layout: LayoutState,
    bus: Arc<dyn Bus>,
) -> (Box<dyn Fn(&Envelope) + Send + Sync>, Box<dyn FnOnce()>) {
    events::wire_with_registry(registry, layout, bus)
}
