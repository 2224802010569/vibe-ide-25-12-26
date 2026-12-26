use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use super::contract::{Command, Event, PathMode};
use super::service::ProjectService;

fn temp_dir(name: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("vibe_ide_{name}_{nanos}"));
    fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

#[test]
fn open_valid_folder_emits_opened_with_root() {
    let dir = temp_dir("open_valid");
    let mut service = ProjectService::new();

    assert_eq!(
        service.handle(Command::RequestOpen),
        Event::PathRequested(PathMode::Open)
    );
    assert_eq!(
        service.handle(Command::PathPicked(dir.clone())),
        Event::Opened { root: dir.clone() }
    );
    assert_eq!(service.current_root(), Some(dir.as_path()));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn new_project_creates_folder_and_emits_opened() {
    let base = temp_dir("new_base");
    let target = base.join("fresh_project");
    let mut service = ProjectService::new();

    assert_eq!(
        service.handle(Command::RequestCreate),
        Event::PathRequested(PathMode::Create)
    );
    assert_eq!(
        service.handle(Command::PathPicked(target.clone())),
        Event::Opened {
            root: target.clone()
        }
    );
    assert!(target.is_dir());
    assert_eq!(service.current_root(), Some(target.as_path()));

    let _ = fs::remove_dir_all(&base);
}

#[test]
fn opening_another_project_switches_current_root() {
    let dir1 = temp_dir("switch_1");
    let dir2 = temp_dir("switch_2");
    let mut service = ProjectService::new();

    service.handle(Command::RequestOpen);
    service.handle(Command::PathPicked(dir1));

    service.handle(Command::RequestOpen);
    assert_eq!(
        service.handle(Command::PathPicked(dir2.clone())),
        Event::Opened { root: dir2.clone() }
    );
    assert_eq!(service.current_root(), Some(dir2.as_path()));

    let _ = fs::remove_dir_all(&dir2);
}

#[test]
fn cancelling_path_picker_keeps_previous_project_without_error() {
    let dir = temp_dir("cancel");
    let mut service = ProjectService::new();

    service.handle(Command::RequestOpen);
    service.handle(Command::PathPicked(dir.clone()));

    service.handle(Command::RequestOpen);
    assert_eq!(service.handle(Command::PathCancelled), Event::Ignored);
    assert_eq!(service.current_root(), Some(dir.as_path()));
    assert_eq!(service.pending_mode(), None);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn new_into_existing_file_or_folder_fails_without_overwriting() {
    let base = temp_dir("existing_file");
    let file_path = base.join("existing.txt");
    fs::write(&file_path, "keep me").expect("write file");

    let mut service = ProjectService::new();
    service.handle(Command::RequestCreate);

    let ev = service.handle(Command::PathPicked(file_path.clone()));
    assert!(matches!(ev, Event::Failed { .. }));
    assert_eq!(fs::read_to_string(&file_path).unwrap(), "keep me");

    let _ = fs::remove_dir_all(&base);
}

#[test]
fn open_missing_folder_fails_and_keeps_previous_project() {
    let dir = temp_dir("keep_old");
    let missing = dir.join("deleted_folder");
    let mut service = ProjectService::new();

    service.handle(Command::RequestOpen);
    service.handle(Command::PathPicked(dir.clone()));

    service.handle(Command::RequestOpen);
    let ev = service.handle(Command::PathPicked(missing));
    assert!(matches!(ev, Event::Failed { .. }));
    assert_eq!(service.current_root(), Some(dir.as_path()));

    let _ = fs::remove_dir_all(&dir);
}
