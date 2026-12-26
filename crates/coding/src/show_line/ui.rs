use std::sync::atomic::{AtomicU64, Ordering};

use render::{
    Align, Contribution, ItemDescriptor, ItemKind, Region, Registry, RegistryError, Section, Slot,
    ViewContainer, ViewDescriptor,
};

use crate::bus::Envelope;

use super::contract::{BUTTON_ID, BUTTON_LABEL, Command, Event, SOURCE, UC_ID};
use super::service::ShowLineService;

fn always() -> bool {
    true
}

/// Registers `show_line` container, view, and PrimarySideBar top button into `Registry`.
pub fn register_ui(registry: &mut Registry) -> Result<(), RegistryError> {
    registry.add(Contribution::Container(ViewContainer {
        id: "coding.sidebar".to_string(),
        title: "Coding".to_string(),
        location: Region::PrimarySideBar,
        order: 10,
        when: always,
    }))?;

    registry.add(Contribution::View(ViewDescriptor {
        id: "coding.show_line.view".to_string(),
        container: "coding.sidebar".to_string(),
        title: "Show Line".to_string(),
        order: 10,
        when: always,
    }))?;

    registry.add(Contribution::Item(ItemDescriptor {
        id: "coding.show_line.za_warudo_btn".to_string(),
        slot: Slot {
            region: Region::PrimarySideBar,
            section: Section::Header,
            align: Align::Start,
        },
        order: 10,
        when: always,
        kind: ItemKind::Button {
            action_id: BUTTON_ID.to_string(),
            label: BUTTON_LABEL.to_string(),
        },
    }))?;

    Ok(())
}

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
