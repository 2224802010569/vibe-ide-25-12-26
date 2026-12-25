use std::sync::{Arc, Mutex};

use crate::bus::{Bus, Envelope};

use super::contract::{BUTTON_ID, BUTTON_LABEL, THE_LINE};
use super::ui::{
    APP_STARTED, CODING_BUTTON_REGISTERED, CODING_LINE_SHOWN, RENDER_BUTTON_CLICKED,
};
use super::register;

struct FakeBus {
    published: Mutex<Vec<Envelope>>,
}

impl FakeBus {
    fn new() -> Self {
        Self {
            published: Mutex::new(Vec::new()),
        }
    }

    fn take_all(&self) -> Vec<Envelope> {
        let mut guard = self.published.lock().expect("lock poisoned");
        std::mem::take(&mut *guard)
    }
}

impl Bus for FakeBus {
    fn publish(&self, event: Envelope) {
        self.published.lock().expect("lock poisoned").push(event);
    }
}

fn make_envelope(action: &str, payload: &str) -> Envelope {
    Envelope {
        id: 1,
        uc_id: "test".to_string(),
        source: "test".to_string(),
        action: action.to_string(),
        payload: payload.to_string(),
    }
}

#[test]
fn app_started_registers_button() {
    let bus = Arc::new(FakeBus::new());
    let handler = register(bus.clone());

    handler(&make_envelope(APP_STARTED, ""));

    let events = bus.take_all();
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].action, CODING_BUTTON_REGISTERED);
    assert_eq!(events[0].payload, format!("{BUTTON_ID}|{BUTTON_LABEL}"));
}

#[test]
fn clicking_button_emits_the_line() {
    let bus = Arc::new(FakeBus::new());
    let handler = register(bus.clone());

    handler(&make_envelope(RENDER_BUTTON_CLICKED, BUTTON_ID));

    let events = bus.take_all();
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].action, CODING_LINE_SHOWN);
    assert_eq!(events[0].payload, THE_LINE);
}

#[test]
fn clicking_unknown_button_is_ignored() {
    let bus = Arc::new(FakeBus::new());
    let handler = register(bus.clone());

    handler(&make_envelope(RENDER_BUTTON_CLICKED, "other_button"));

    let events = bus.take_all();
    assert!(events.is_empty());
}
