use std::sync::Arc;

use crate::bus::{Bus, Envelope};

use super::ui::ShowLineUi;

/// Wires the `show_line` use case to the event bus.
pub fn wire(bus: Arc<dyn Bus>) -> Box<dyn Fn(&Envelope) + Send + Sync> {
    let ui = ShowLineUi::new();
    Box::new(move |envelope: &Envelope| {
        if let Some(out) = ui.on_envelope(envelope) {
            bus.publish(out);
        }
    })
}
