use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use contracts::{
    ACTION_CODING_LINE_SHOWN, ACTION_CODING_PROJECT_PATH_REQUESTED, ACTION_RENDER_BUTTON_CLICKED,
    ACTION_RENDER_PATH_CANCELLED, ACTION_RENDER_PATH_PICKED, Bus, Envelope,
};
use ui_api::{LayoutState, Registry};

use super::contract::{Command, Event, SOURCE, UC_ID};
use super::service::WindowService;
use super::ui::run_window;

static NEXT_ID: AtomicU64 = AtomicU64::new(1);

pub fn dispatch_command(service: &Mutex<WindowService>, bus: &dyn Bus, command: Command) {
    let event = match service.lock() {
        Ok(mut guard) => guard.handle(command),
        Err(_) => return,
    };

    if let Event::ButtonClicked { button_id } = event {
        publish_action(bus, ACTION_RENDER_BUTTON_CLICKED, button_id);
    }
}

pub fn publish_path_result(bus: &dyn Bus, path: Option<PathBuf>) {
    match path {
        Some(p) => publish_action(bus, ACTION_RENDER_PATH_PICKED, p.to_string_lossy().into_owned()),
        None => publish_action(bus, ACTION_RENDER_PATH_CANCELLED, String::new()),
    }
}

fn publish_action(bus: &dyn Bus, action: &str, payload: String) {
    let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
    bus.publish(Envelope {
        id,
        uc_id: UC_ID.to_string(),
        source: SOURCE.to_string(),
        action: action.to_string(),
        payload,
    });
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

    let (refresh_tx, refresh_rx) = async_channel::unbounded::<()>();
    let (path_req_tx, path_req_rx) = async_channel::unbounded::<String>();

    let handler = Box::new(move |envelope: &Envelope| {
        if envelope.action == ACTION_CODING_LINE_SHOWN {
            dispatch_command(
                &service_for_bus,
                &*bus_for_handler,
                Command::AppendLine {
                    line: envelope.payload.clone(),
                },
            );
            let _ = refresh_tx.try_send(());
        } else if envelope.action == ACTION_CODING_PROJECT_PATH_REQUESTED {
            let _ = path_req_tx.try_send(envelope.payload.clone());
        }
    });

    let run_ui = Box::new(move || {
        run_window(registry, layout, service, bus, refresh_rx, path_req_rx)
    });
    (handler, run_ui)
}
