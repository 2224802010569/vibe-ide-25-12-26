use std::path::PathBuf;

pub const UC_ID: &str = "coding.project";
pub const SOURCE: &str = "coding";

pub const MENU_ENTRY_OPEN_ID: &str = "coding.project.open_entry";
pub const MENU_ENTRY_NEW_ID: &str = "coding.project.new_entry";
pub const ACTION_OPEN: &str = "coding.project.open";
pub const ACTION_NEW: &str = "coding.project.new";
pub const MENU_LABEL: &str = "File ▾";
pub const ENTRY_OPEN_LABEL: &str = "Open";
pub const ENTRY_NEW_LABEL: &str = "New";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PathMode {
    Open,
    Create,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    RequestOpen,
    RequestCreate,
    PathPicked(PathBuf),
    PathCancelled,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    PathRequested(PathMode),
    Opened { root: PathBuf },
    Failed { reason: String },
    Ignored,
}
