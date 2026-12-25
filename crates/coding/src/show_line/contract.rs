pub const UC_ID: &str = "coding.show_line";
pub const SOURCE: &str = "coding";
pub const BUTTON_ID: &str = "za_warudo_btn";
pub const BUTTON_LABEL: &str = "The World";
pub const THE_LINE: &str = "Za Wārudo! Toki yo tomare!";

/// Commands sent from UI/adapter to `ShowLineService`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    RegisterButton,
    ClickButton { button_id: String },
}

/// Events emitted by `ShowLineService`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    ButtonRegistered { button_id: String, label: String },
    LineShown { line: String },
    Ignored,
}
