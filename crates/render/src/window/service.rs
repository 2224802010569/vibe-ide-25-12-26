use super::contract::{Command, Event};

/// Pure state management for the `window` use case (no GPUI/UI imports).
#[derive(Default)]
pub struct WindowService {
    lines: Vec<String>,
}

impl WindowService {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn lines(&self) -> &[String] {
        &self.lines
    }

    pub fn handle(&mut self, command: Command) -> Event {
        match command {
            Command::AppendLine { line } => {
                self.lines.push(line);
                Event::LinesUpdated {
                    lines: self.lines.clone(),
                }
            }
            Command::ClickButton { button_id } => {
                if button_id.is_empty() {
                    Event::Ignored
                } else {
                    Event::ButtonClicked { button_id }
                }
            }
        }
    }
}
