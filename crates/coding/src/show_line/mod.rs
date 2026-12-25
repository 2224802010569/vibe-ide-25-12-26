pub mod contract;
pub mod events;
pub mod service;
pub mod ui;

#[cfg(test)]
mod tests;

use std::sync::Arc;

use crate::bus::{Bus, Envelope};

/// Registers the `show_line` use case onto the event bus.
pub fn register(bus: Arc<dyn Bus>) -> Box<dyn Fn(&Envelope) + Send + Sync> {
    events::wire(bus)
}
