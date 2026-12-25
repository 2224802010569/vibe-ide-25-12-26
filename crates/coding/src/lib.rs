pub mod bus;
pub mod show_line;

use std::sync::Arc;

use bus::{Bus, Envelope};

pub type EventHandler = Box<dyn Fn(&Envelope) + Send + Sync>;

/// Registers all use cases in the `coding` crate and returns their event handlers.
pub fn register(bus: Arc<dyn Bus>) -> Vec<EventHandler> {
    vec![show_line::register(bus)]
}
