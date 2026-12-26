use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

use contracts::{
    ACTION_CODING_PROJECT_FAILED, ACTION_CODING_PROJECT_OPENED,
    ACTION_CODING_PROJECT_PATH_REQUESTED, ACTION_RENDER_BUTTON_CLICKED,
    ACTION_RENDER_PATH_CANCELLED, ACTION_RENDER_PATH_PICKED, Envelope, MENU_FILE,
    PATH_MODE_CREATE, PATH_MODE_OPEN,
};
use ui_api::{
    Align, Contribution, MenuDescriptor, MenuEntryDescriptor, Region, Registry, RegistryError,
    Section, Slot,
};

use super::contract::{
    ACTION_NEW, ACTION_OPEN, Command, ENTRY_NEW_LABEL, ENTRY_OPEN_LABEL, Event, MENU_ENTRY_NEW_ID,
    MENU_ENTRY_OPEN_ID, MENU_LABEL, PathMode, SOURCE, UC_ID,
};
use super::service::ProjectService;

static NEXT_ID: AtomicU64 = AtomicU64::new(1);

fn always() -> bool {
    true
}

/// Registers the `File ▾` menu and its `Open` / `New` entries into `Registry`.
pub fn register_ui(registry: &mut Registry) -> Result<(), RegistryError> {
    registry.add(Contribution::Menu(MenuDescriptor {
        id: MENU_FILE.to_string(),
        slot: Slot {
            region: Region::TitleBar,
            section: Section::Header,
            align: Align::Start,
        },
        label: MENU_LABEL.to_string(),
        order: 10,
        when: always,
    }))?;

    registry.add(Contribution::MenuEntry(MenuEntryDescriptor {
        id: MENU_ENTRY_OPEN_ID.to_string(),
        menu: MENU_FILE.to_string(),
        label: ENTRY_OPEN_LABEL.to_string(),
        order: 10,
        when: always,
        action_id: ACTION_OPEN.to_string(),
    }))?;

    registry.add(Contribution::MenuEntry(MenuEntryDescriptor {
        id: MENU_ENTRY_NEW_ID.to_string(),
        menu: MENU_FILE.to_string(),
        label: ENTRY_NEW_LABEL.to_string(),
        order: 20,
        when: always,
        action_id: ACTION_NEW.to_string(),
    }))?;

    Ok(())
}

/// Translates bus envelopes into `ProjectService` commands and maps events back to envelopes.
pub struct ProjectUi {
    service: Mutex<ProjectService>,
}

impl Default for ProjectUi {
    fn default() -> Self {
        Self::new()
    }
}

impl ProjectUi {
    pub fn new() -> Self {
        Self {
            service: Mutex::new(ProjectService::new()),
        }
    }

    pub fn on_envelope(&self, envelope: &Envelope) -> Option<Envelope> {
        let command = match envelope.action.as_str() {
            ACTION_RENDER_BUTTON_CLICKED => match envelope.payload.as_str() {
                ACTION_OPEN => Command::RequestOpen,
                ACTION_NEW => Command::RequestCreate,
                _ => return None,
            },
            ACTION_RENDER_PATH_PICKED => Command::PathPicked(PathBuf::from(&envelope.payload)),
            ACTION_RENDER_PATH_CANCELLED => Command::PathCancelled,
            _ => return None,
        };

        let event = match self.service.lock() {
            Ok(mut guard) => guard.handle(command),
            Err(_) => return None,
        };
        to_envelope(event)
    }
}

fn to_envelope(event: Event) -> Option<Envelope> {
    let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
    match event {
        Event::PathRequested(mode) => {
            let payload = match mode {
                PathMode::Open => PATH_MODE_OPEN,
                PathMode::Create => PATH_MODE_CREATE,
            };
            Some(Envelope {
                id,
                uc_id: UC_ID.to_string(),
                source: SOURCE.to_string(),
                action: ACTION_CODING_PROJECT_PATH_REQUESTED.to_string(),
                payload: payload.to_string(),
            })
        }
        Event::Opened { root } => Some(Envelope {
            id,
            uc_id: UC_ID.to_string(),
            source: SOURCE.to_string(),
            action: ACTION_CODING_PROJECT_OPENED.to_string(),
            payload: root.to_string_lossy().into_owned(),
        }),
        Event::Failed { reason } => Some(Envelope {
            id,
            uc_id: UC_ID.to_string(),
            source: SOURCE.to_string(),
            action: ACTION_CODING_PROJECT_FAILED.to_string(),
            payload: reason,
        }),
        Event::Ignored => None,
    }
}
