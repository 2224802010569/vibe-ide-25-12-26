use super::contract::{ButtonSpec, Command, Event};

/// Pure state management for the `window` use case (no Win32/UI imports).
#[derive(Default)]
pub struct WindowService {
    button: Option<ButtonSpec>,
    lines: Vec<String>,
}

impl WindowService {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn button(&self) -> Option<&ButtonSpec> {
        self.button.as_ref()
    }

    pub fn lines(&self) -> &[String] {
        &self.lines
    }

    pub fn handle(&mut self, command: Command) -> Event {
        match command {
            Command::SetButton { id, label } => {
                self.button = Some(ButtonSpec { id, label });
                Event::StateUpdated {
                    button: self.button.clone(),
                    lines: self.lines.clone(),
                }
            }
            Command::AppendLine { line } => {
                self.lines.push(line);
                Event::StateUpdated {
                    button: self.button.clone(),
                    lines: self.lines.clone(),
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
