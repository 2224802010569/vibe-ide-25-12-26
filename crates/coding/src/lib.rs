pub mod file_tree;
pub mod project;

use std::path::PathBuf;
use std::sync::Arc;

use async_channel::Receiver;
use contracts::{Bus, EventHandler};
use ui_api::{Registry, RegistryError};

/// Registers all UI contributions from `coding` into the shared `Registry`.
pub fn register_ui(
    registry: &mut Registry,
    bus: Arc<dyn Bus>,
    file_tree_rx: Receiver<PathBuf>,
) -> Result<(), RegistryError> {
    project::register_ui(registry)?;
    file_tree::register_ui(registry, bus, file_tree_rx)
}

/// Registers all use cases in the `coding` crate and returns their event handlers
/// plus the `file_tree` root receiver.
pub fn register(bus: Arc<dyn Bus>) -> (Vec<EventHandler>, Receiver<PathBuf>) {
    let (file_tree_rx, file_tree_handler) = file_tree::register();
    let handlers = vec![project::register(bus), file_tree_handler];
    (handlers, file_tree_rx)
}
