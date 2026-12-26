use std::fs;
use std::path::{Path, PathBuf};

use super::contract::{Command, Event, PathMode};

/// Pure state and filesystem validation for `coding/project` (no UI imports).
#[derive(Default)]
pub struct ProjectService {
    current_root: Option<PathBuf>,
    pending_mode: Option<PathMode>,
}

impl ProjectService {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn current_root(&self) -> Option<&Path> {
        self.current_root.as_deref()
    }

    pub fn pending_mode(&self) -> Option<PathMode> {
        self.pending_mode
    }

    pub fn handle(&mut self, command: Command) -> Event {
        match command {
            Command::RequestOpen => {
                self.pending_mode = Some(PathMode::Open);
                Event::PathRequested(PathMode::Open)
            }
            Command::RequestCreate => {
                self.pending_mode = Some(PathMode::Create);
                Event::PathRequested(PathMode::Create)
            }
            Command::PathCancelled => {
                self.pending_mode = None;
                Event::Ignored
            }
            Command::PathPicked(path) => match self.pending_mode.take() {
                Some(PathMode::Open) => self.open_existing(path),
                Some(PathMode::Create) => self.create_new(path),
                None => Event::Ignored,
            },
        }
    }

    fn open_existing(&mut self, path: PathBuf) -> Event {
        if !path.is_dir() {
            return Event::Failed {
                reason: format!("directory does not exist: {}", path.display()),
            };
        }
        if let Err(err) = fs::read_dir(&path) {
            return Event::Failed {
                reason: format!("cannot read directory {}: {err}", path.display()),
            };
        }
        self.current_root = Some(path.clone());
        Event::Opened { root: path }
    }

    fn create_new(&mut self, path: PathBuf) -> Event {
        if path.exists() {
            return Event::Failed {
                reason: format!("path already exists: {}", path.display()),
            };
        }
        if let Err(err) = fs::create_dir_all(&path) {
            return Event::Failed {
                reason: format!("cannot create directory {}: {err}", path.display()),
            };
        }
        self.current_root = Some(path.clone());
        Event::Opened { root: path }
    }
}
