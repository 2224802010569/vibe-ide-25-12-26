pub const ACTION_APP_STARTED: &str = "app.started";
pub const ACTION_RENDER_BUTTON_CLICKED: &str = "render.button_clicked";
pub const ACTION_RENDER_PATH_PICKED: &str = "render.path_picked";
pub const ACTION_RENDER_PATH_CANCELLED: &str = "render.path_cancelled";

pub const ACTION_CODING_BUTTON_REGISTERED: &str = "coding.button_registered";
pub const ACTION_CODING_LINE_SHOWN: &str = "coding.line_shown";
pub const ACTION_CODING_PROJECT_OPEN: &str = "coding.project.open";
pub const ACTION_CODING_PROJECT_NEW: &str = "coding.project.new";
pub const ACTION_CODING_PROJECT_PATH_REQUESTED: &str = "coding.project.path_requested";
pub const ACTION_CODING_PROJECT_OPENED: &str = "coding.project.opened";
pub const ACTION_CODING_PROJECT_FAILED: &str = "coding.project.failed";
pub const ACTION_CODING_FILE_TREE_FILE_SELECTED: &str = "coding.file_tree.file_selected";

pub const MENU_FILE: &str = "file";
pub const CONTAINER_EXPLORER: &str = "coding.explorer";
pub const PATH_MODE_OPEN: &str = "open";
pub const PATH_MODE_CREATE: &str = "create";

/// Shared event envelope passed across module crates.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Envelope {
    pub id: u64,
    pub uc_id: String,
    pub source: String,
    pub action: String,
    pub payload: String,
}

pub type EventHandler = Box<dyn Fn(&Envelope) + Send + Sync>;

/// Event bus interface used by modules to publish envelopes.
pub trait Bus: Send + Sync {
    fn publish(&self, event: Envelope);
}
