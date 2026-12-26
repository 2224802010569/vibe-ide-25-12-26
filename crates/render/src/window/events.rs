use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use crate::bus::{Bus, Envelope};
use crate::layout::LayoutState;
use crate::registry::Registry;

use super::contract::{Command, Event, SOURCE, UC_ID};
use super::service::WindowService;
use super::ui::run_window;

pub const CODING_LINE_SHOWN: &str = "coding.line_shown";
pub const RENDER_BUTTON_CLICKED: &str = "render.button_clicked";

static NEXT_ID: AtomicU64 = AtomicU64::new(1);

pub fn dispatch_command(service: &Mutex<WindowService>, bus: &dyn Bus, command: Command) {
    let event = match service.lock() {
        Ok(mut guard) => guard.handle(command),
        Err(_) => return,
    };

    if let Event::ButtonClicked { button_id } = event {
        let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        bus.publish(Envelope {
            id,
            uc_id: UC_ID.to_string(),
            source: SOURCE.to_string(),
            action: RENDER_BUTTON_CLICKED.to_string(),
            payload: button_id,
        });
    }
}

/// Wires the `window` use case to the event bus and returns the UI runner.
pub fn wire(bus: Arc<dyn Bus>) -> (Box<dyn Fn(&Envelope) + Send + Sync>, Box<dyn FnOnce()>) {
    wire_with_registry(Registry::new(), LayoutState::default(), bus)
}

/// Wires the `window` use case with a validated `Registry` and `LayoutState`.
pub fn wire_with_registry(
    registry: Registry,
    layout: LayoutState,
    bus: Arc<dyn Bus>,
) -> (Box<dyn Fn(&Envelope) + Send + Sync>, Box<dyn FnOnce()>) {
    let service = Arc::new(Mutex::new(WindowService::new()));
    let service_for_bus = service.clone();
    let bus_for_handler = bus.clone();

    let handler = Box::new(move |envelope: &Envelope| {
        if envelope.action == CODING_LINE_SHOWN {
            dispatch_command(
                &service_for_bus,
                &*bus_for_handler,
                Command::AppendLine {
                    line: envelope.payload.clone(),
                },
            );
        }
    });

    let run_ui = Box::new(move || run_window(registry, layout, service, bus));
    (handler, run_ui)
}
