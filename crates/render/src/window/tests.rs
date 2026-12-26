use std::sync::{Arc, Mutex};

use crate::bus::{Bus, Envelope};

use super::contract::{Command, Event};
use super::events::{CODING_BUTTON_REGISTERED, CODING_LINE_SHOWN};
use super::register;
use super::service::WindowService;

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
fn service_stores_button_and_line_and_emits_click() {
    let mut service = WindowService::new();

    let ev = service.handle(Command::SetButton {
        id: "btn1".to_string(),
        label: "The World".to_string(),
    });
    assert!(matches!(ev, Event::StateUpdated { button: Some(_), .. }));

    let click = service.handle(Command::ClickButton);
    assert_eq!(
        click,
        Event::ButtonClicked {
            button_id: "btn1".to_string()
        }
    );

    let line = service.handle(Command::AppendLine {
        line: "Za Wārudo! Toki yo tomare!".to_string(),
    });
    assert!(matches!(line, Event::StateUpdated { lines, .. } if lines == ["Za Wārudo! Toki yo tomare!"]));

    let line2 = service.handle(Command::AppendLine {
        line: "Second line".to_string(),
    });
    assert!(
        matches!(line2, Event::StateUpdated { lines, .. } if lines == ["Za Wārudo! Toki yo tomare!", "Second line"])
    );
}

#[test]
fn clicking_without_button_is_ignored() {
    let mut service = WindowService::new();
    assert_eq!(service.handle(Command::ClickButton), Event::Ignored);
}

#[test]
fn malformed_button_payload_does_not_crash() {
    let bus = Arc::new(FakeBus::new());
    let (handler, _run_ui) = register(bus.clone());

    handler(&make_envelope(CODING_BUTTON_REGISTERED, "missing_separator"));
    handler(&make_envelope(CODING_LINE_SHOWN, "Za Wārudo! Toki yo tomare!"));

    assert!(bus.take_all().is_empty());
}
