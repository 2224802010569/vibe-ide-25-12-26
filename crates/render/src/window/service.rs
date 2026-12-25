use super::contract::{ButtonSpec, Command, Event};

/// Pure state management for the `window` use case (no Win32/UI imports).
#[derive(Default)]
pub struct WindowService {
    button: Option<ButtonSpec>,
    line: Option<String>,
}

impl WindowService {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn button(&self) -> Option<&ButtonSpec> {
        self.button.as_ref()
    }

    pub fn line(&self) -> Option<&str> {
        self.line.as_deref()
    }

    pub fn handle(&mut self, command: Command) -> Event {
        match command {
            Command::SetButton { id, label } => {
                self.button = Some(ButtonSpec { id, label });
                Event::StateUpdated {
                    button: self.button.clone(),
                    line: self.line.clone(),
                }
            }
            Command::SetLine { line } => {
                self.line = Some(line);
                Event::StateUpdated {
                    button: self.button.clone(),
                    line: self.line.clone(),
                }
            }
            Command::ClickButton => match &self.button {
                Some(btn) => Event::ButtonClicked {
                    button_id: btn.id.clone(),
                },
                None => Event::Ignored,
            },
        }
    }
}
