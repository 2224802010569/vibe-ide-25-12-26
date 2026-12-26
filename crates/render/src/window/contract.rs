pub const UC_ID: &str = "render.window";
pub const SOURCE: &str = "render";

/// Commands sent to `WindowService`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    AppendLine { line: String },
    ClickButton { button_id: String },
}

/// Events emitted by `WindowService`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    LinesUpdated { lines: Vec<String> },
    ButtonClicked { button_id: String },
    Ignored,
}
