use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use super::service::FileTreeService;

fn temp_project(name: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("vibe_ide_ft_{name}_{nanos}"));
    fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

#[test]
fn open_project_sorts_folders_first_and_hides_dot_git() {
    let root = temp_project("open");
    fs::create_dir(root.join(".git")).unwrap();
    fs::create_dir(root.join("src")).unwrap();
    fs::write(root.join("Cargo.toml"), "").unwrap();

    let mut svc = FileTreeService::new();
    svc.set_root(root.clone()).unwrap();
    let rows = svc.visible_rows();
    let names: Vec<&str> = rows.iter().map(|r| r.name.as_str()).collect();
    assert_eq!(names, vec!["src", "Cargo.toml"]);

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn select_folder_and_create_file_places_file_inside_folder() {
    let root = temp_project("create_in_folder");
    let src = root.join("src");
    fs::create_dir(&src).unwrap();

    let mut svc = FileTreeService::new();
    svc.set_root(root.clone()).unwrap();
    svc.select(Some(fs::canonicalize(&src).unwrap()));

    let created = svc.create_file("a.py").unwrap();
    assert!(created.is_file());
    assert_eq!(created.parent().unwrap(), fs::canonicalize(&src).unwrap());

    let rows = svc.visible_rows();
    let names: Vec<&str> = rows.iter().map(|r| r.name.as_str()).collect();
    assert_eq!(names, vec!["src", "a.py"]);

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn rename_expanded_folder_preserves_contents_and_expansion() {
    let root = temp_project("rename_folder");
    let src = root.join("src");
    fs::create_dir(&src).unwrap();
    fs::write(src.join("main.rs"), "fn main() {}").unwrap();

    let mut svc = FileTreeService::new();
    svc.set_root(root.clone()).unwrap();
    let canon_src = fs::canonicalize(&src).unwrap();
    svc.toggle_expand(&canon_src).unwrap();
    assert!(svc.is_expanded(&canon_src));

    let renamed = svc.rename(&canon_src, "app").unwrap();
    assert!(renamed.join("main.rs").is_file());
    assert!(svc.is_expanded(&renamed));

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn delete_file_removes_it_from_disk() {
    let root = temp_project("delete_file");
    let file = root.join("bye.txt");
    fs::write(&file, "x").unwrap();

    let mut svc = FileTreeService::new();
    svc.set_root(root.clone()).unwrap();
    let canon_file = fs::canonicalize(&file).unwrap();
    svc.delete(&canon_file).unwrap();
    assert!(!file.exists());
    assert!(svc.visible_rows().is_empty());

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn collapse_all_collapses_all_expanded_folders() {
    let root = temp_project("collapse");
    let src = root.join("src");
    fs::create_dir(&src).unwrap();
    fs::write(src.join("lib.rs"), "").unwrap();

    let mut svc = FileTreeService::new();
    svc.set_root(root.clone()).unwrap();
    let canon_src = fs::canonicalize(&src).unwrap();
    svc.toggle_expand(&canon_src).unwrap();
    assert_eq!(svc.visible_rows().len(), 2);

    svc.collapse_all();
    assert_eq!(svc.visible_rows().len(), 1);

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn duplicate_name_auto_suffixes_without_overwriting() {
    let root = temp_project("suffix");
    fs::write(root.join("a.py"), "original").unwrap();

    let mut svc = FileTreeService::new();
    svc.set_root(root.clone()).unwrap();

    let first = svc.create_file("a.py").unwrap();
    let second = svc.create_file("a.py").unwrap();
    assert_eq!(first.file_name().unwrap().to_string_lossy(), "a (1).py");
    assert_eq!(second.file_name().unwrap().to_string_lossy(), "a (2).py");
    assert_eq!(fs::read_to_string(root.join("a.py")).unwrap(), "original");

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn path_outside_root_is_rejected() {
    let root = temp_project("inside");
    let outside = temp_project("outside");
    let outside_file = outside.join("secret.txt");
    fs::write(&outside_file, "nope").unwrap();

    let mut svc = FileTreeService::new();
    svc.set_root(root.clone()).unwrap();
    assert!(svc.delete(&outside_file).is_err());
    assert!(outside_file.exists());

    let _ = fs::remove_dir_all(&root);
    let _ = fs::remove_dir_all(&outside);
}

#[test]
fn externally_deleted_item_returns_error_and_refreshes() {
    let root = temp_project("ext_del");
    let file = root.join("ghost.txt");
    fs::write(&file, "").unwrap();

    let mut svc = FileTreeService::new();
    svc.set_root(root.clone()).unwrap();
    let canon_file = fs::canonicalize(&file).unwrap();
    fs::remove_file(&file).unwrap();

    assert!(svc.delete(&canon_file).is_err());
    assert!(svc.visible_rows().is_empty());

    let _ = fs::remove_dir_all(&root);
}
