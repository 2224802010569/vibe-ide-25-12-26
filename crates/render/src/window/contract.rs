pub const UC_ID: &str = "render.window";
pub const SOURCE: &str = "render";

/// Button metadata displayed by the renderer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ButtonSpec {
    pub id: String,
    pub label: String,
}

/// Commands sent to `WindowService`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    SetButton { id: String, label: String },
    AppendLine { line: String },
    ClickButton,
}

/// Events emitted by `WindowService`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    StateUpdated {
        button: Option<ButtonSpec>,
        lines: Vec<String>,
    },
    ButtonClicked {
        button_id: String,
    },
    Ignored,
}
