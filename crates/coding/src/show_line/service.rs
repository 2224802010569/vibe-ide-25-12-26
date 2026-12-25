use super::contract::{BUTTON_ID, BUTTON_LABEL, THE_LINE, Command, Event};

/// Pure business logic for the `show_line` use case (no UI imports).
pub struct ShowLineService {
    button_id: String,
    button_label: String,
    line: String,
}

impl Default for ShowLineService {
    fn default() -> Self {
        Self::new()
    }
}

impl ShowLineService {
    pub fn new() -> Self {
        Self {
            button_id: BUTTON_ID.to_string(),
            button_label: BUTTON_LABEL.to_string(),
            line: THE_LINE.to_string(),
        }
    }

    /// Processes a command and returns the resulting domain event.
    pub fn handle(&self, command: Command) -> Event {
        match command {
            Command::RegisterButton => Event::ButtonRegistered {
                button_id: self.button_id.clone(),
                label: self.button_label.clone(),
            },
            Command::ClickButton { button_id } => {
                if button_id == self.button_id {
                    Event::LineShown {
                        line: self.line.clone(),
                    }
                } else {
                    Event::Ignored
                }
            }
        }
    }
}
