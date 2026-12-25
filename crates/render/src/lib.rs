pub mod bus;
pub mod window;

use std::sync::Arc;

use bus::{Bus, Envelope};

pub type EventHandler = Box<dyn Fn(&Envelope) + Send + Sync>;

/// Registers all use cases in the `render` crate and returns event handlers
/// plus a closure that runs the UI window loop on the main thread.
pub fn register(bus: Arc<dyn Bus>) -> (Vec<EventHandler>, Box<dyn FnOnce()>) {
    let (handler, run_ui) = window::register(bus);
    (vec![handler], run_ui)
}
