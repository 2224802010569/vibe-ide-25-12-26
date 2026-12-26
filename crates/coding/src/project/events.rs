use std::sync::Arc;

use contracts::{Bus, Envelope};

use super::ui::ProjectUi;

/// Wires the `project` use case to the event bus.
pub fn wire(bus: Arc<dyn Bus>) -> Box<dyn Fn(&Envelope) + Send + Sync> {
    let ui = ProjectUi::new();
    Box::new(move |envelope: &Envelope| {
        if let Some(out) = ui.on_envelope(envelope) {
            bus.publish(out);
        }
    })
}
