use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use crate::bus::{Bus, Envelope};
use crate::layout::LayoutState;
use crate::registry::{ItemKind, Region, Registry};

use super::contract::{Command, Event, SOURCE, UC_ID};
use super::service::WindowService;
use super::ui::{WindowBridge, run_window};

pub const CODING_BUTTON_REGISTERED: &str = "coding.button_registered";
pub const CODING_LINE_SHOWN: &str = "coding.line_shown";
pub const RENDER_BUTTON_CLICKED: &str = "render.button_clicked";

static NEXT_ID: AtomicU64 = AtomicU64::new(1);

fn apply_command(
    service: &Mutex<WindowService>,
    bridge: &WindowBridge,
    bus: &dyn Bus,
    command: Command,
) {
    let event = match service.lock() {
        Ok(mut guard) => guard.handle(command),
        Err(_) => return,
    };

    match event {
        Event::StateUpdated { button, lines } => bridge.update(button, lines),
        Event::ButtonClicked { button_id } => {
            let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
            bus.publish(Envelope {
                id,
                uc_id: UC_ID.to_string(),
                source: SOURCE.to_string(),
                action: RENDER_BUTTON_CLICKED.to_string(),
                payload: button_id,
            });
        }
        Event::Ignored => {}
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
    let mut initial_service = WindowService::new();
    seed_sidebar_button(&registry, &mut initial_service);

    let service = Arc::new(Mutex::new(initial_service));
    let service_for_click = service.clone();
    let bus_for_click = bus.clone();

    let bridge_holder: Arc<Mutex<Option<Arc<WindowBridge>>>> = Arc::new(Mutex::new(None));
    let bridge_for_click = bridge_holder.clone();

    let bridge = Arc::new(WindowBridge::new(
        registry,
        layout,
        Arc::new(move || {
            if let Ok(guard) = bridge_for_click.lock()
                && let Some(b) = guard.as_ref()
            {
                apply_command(&service_for_click, b, &*bus_for_click, Command::ClickButton);
            }
        }),
    ));

    if let Ok(mut guard) = bridge_holder.lock() {
        *guard = Some(bridge.clone());
    }
    sync_initial_state(&service, &bridge);

    let bridge_for_bus = bridge.clone();
    let handler = Box::new(move |envelope: &Envelope| {
        let command = match envelope.action.as_str() {
            CODING_BUTTON_REGISTERED => {
                let Some((id, label)) = envelope.payload.split_once('|') else {
                    return;
                };
                Command::SetButton {
                    id: id.to_string(),
                    label: label.to_string(),
                }
            }
            CODING_LINE_SHOWN => Command::AppendLine {
                line: envelope.payload.clone(),
            },
            _ => return,
        };
        apply_command(&service, &bridge_for_bus, &*bus, command);
    });

    let run_ui = Box::new(move || run_window(bridge));
    (handler, run_ui)
}

fn seed_sidebar_button(registry: &Registry, service: &mut WindowService) {
    for item in registry.items_in_region(Region::PrimarySideBar) {
        if let ItemKind::Button { action_id, label } = &item.kind {
            service.handle(Command::SetButton {
                id: action_id.clone(),
                label: label.clone(),
            });
            break;
        }
    }
}

fn sync_initial_state(service: &Mutex<WindowService>, bridge: &WindowBridge) {
    if let Ok(guard) = service.lock() {
        bridge.update(guard.button().cloned(), guard.lines().to_vec());
    }
}
