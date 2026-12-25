use std::sync::atomic::{AtomicU64, Ordering};

use crate::bus::Envelope;

use super::contract::{Command, Event, SOURCE, UC_ID};
use super::service::ShowLineService;

pub const APP_STARTED: &str = "app.started";
pub const RENDER_BUTTON_CLICKED: &str = "render.button_clicked";
pub const CODING_BUTTON_REGISTERED: &str = "coding.button_registered";
pub const CODING_LINE_SHOWN: &str = "coding.line_shown";

static NEXT_ID: AtomicU64 = AtomicU64::new(1);

/// Translates incoming bus envelopes into `ShowLineService` commands and maps
/// resulting service events back to bus envelopes.
pub struct ShowLineUi {
    service: ShowLineService,
}

impl Default for ShowLineUi {
    fn default() -> Self {
        Self::new()
    }
}

impl ShowLineUi {
    pub fn new() -> Self {
        Self {
            service: ShowLineService::new(),
        }
    }

    pub fn on_envelope(&self, envelope: &Envelope) -> Option<Envelope> {
        let command = match envelope.action.as_str() {
            APP_STARTED => Command::RegisterButton,
            RENDER_BUTTON_CLICKED => Command::ClickButton {
                button_id: envelope.payload.clone(),
            },
            _ => return None,
        };

        let event = self.service.handle(command);
        self.to_envelope(event)
    }

    fn to_envelope(&self, event: Event) -> Option<Envelope> {
        let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        match event {
            Event::ButtonRegistered { button_id, label } => Some(Envelope {
                id,
                uc_id: UC_ID.to_string(),
                source: SOURCE.to_string(),
                action: CODING_BUTTON_REGISTERED.to_string(),
                payload: format!("{button_id}|{label}"),
            }),
            Event::LineShown { line } => Some(Envelope {
                id,
                uc_id: UC_ID.to_string(),
                source: SOURCE.to_string(),
                action: CODING_LINE_SHOWN.to_string(),
                payload: line,
            }),
            Event::Ignored => None,
        }
    }
}
