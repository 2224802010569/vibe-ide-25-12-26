use std::sync::{Arc, Mutex};

use contracts::{
    ACTION_CODING_LINE_SHOWN, ACTION_RENDER_BUTTON_CLICKED, Bus, Envelope,
};

use super::contract::{Command, Event};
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
fn service_appends_lines_and_emits_click_for_any_button_id() {
    let mut service = WindowService::new();

    let click = service.handle(Command::ClickButton {
        button_id: "btn1".to_string(),
    });
    assert_eq!(
        click,
        Event::ButtonClicked {
            button_id: "btn1".to_string()
        }
    );

    let line = service.handle(Command::AppendLine {
        line: "Za Wārudo! Toki yo tomare!".to_string(),
    });
    assert_eq!(
        line,
        Event::LinesUpdated {
            lines: vec!["Za Wārudo! Toki yo tomare!".to_string()]
        }
    );

    let line2 = service.handle(Command::AppendLine {
        line: "Second line".to_string(),
    });
    assert_eq!(
        line2,
        Event::LinesUpdated {
            lines: vec![
                "Za Wārudo! Toki yo tomare!".to_string(),
                "Second line".to_string(),
            ]
        }
    );
}

#[test]
fn clicking_empty_button_id_is_ignored() {
    let mut service = WindowService::new();
    assert_eq!(
        service.handle(Command::ClickButton {
            button_id: String::new()
        }),
        Event::Ignored
    );
}

#[test]
fn unknown_bus_action_does_not_publish() {
    let bus = Arc::new(FakeBus::new());
    let (handler, _run_ui) = register(bus.clone());

    handler(&make_envelope(ACTION_CODING_LINE_SHOWN, "Za Wārudo! Toki yo tomare!"));
    handler(&make_envelope(ACTION_RENDER_BUTTON_CLICKED, "ignored"));

    assert!(bus.take_all().is_empty());
}
