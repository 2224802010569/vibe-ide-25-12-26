use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TreeEntry {
    pub path: PathBuf,
    pub name: String,
    pub is_dir: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TreeRow {
    pub path: PathBuf,
    pub name: String,
    pub is_dir: bool,
    pub depth: usize,
    pub is_expanded: bool,
}

/// Pure filesystem & state service for `coding/file_tree` (no GPUI imports).
#[derive(Default)]
pub struct FileTreeService {
    root: Option<PathBuf>,
    expanded: HashSet<PathBuf>,
    selected: Option<PathBuf>,
    children: HashMap<PathBuf, Vec<TreeEntry>>,
}

impl FileTreeService {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn root(&self) -> Option<&Path> {
        self.root.as_deref()
    }

    pub fn selected(&self) -> Option<&Path> {
        self.selected.as_deref()
    }

    pub fn is_expanded(&self, path: &Path) -> bool {
        self.expanded.contains(path)
    }

    pub fn root_name(&self) -> Option<String> {
        self.root
            .as_ref()
            .and_then(|p| p.file_name())
            .map(|n| n.to_string_lossy().into_owned())
    }

    pub fn set_root(&mut self, root: PathBuf) -> Result<(), String> {
        let canonical = fs::canonicalize(&root)
            .map_err(|e| format!("cannot open project root {}: {e}", root.display()))?;
        self.root = Some(canonical.clone());
        self.expanded.clear();
        self.selected = None;
        self.children.clear();
        self.read_dir_into_cache(&canonical)
    }

    pub fn select(&mut self, path: Option<PathBuf>) {
        self.selected = path;
    }

    pub fn collapse_all(&mut self) {
        self.expanded.clear();
    }

    pub fn toggle_expand(&mut self, path: &Path) -> Result<(), String> {
        if self.expanded.contains(path) {
            self.expanded.remove(path);
            return Ok(());
        }
        self.ensure_inside_root("expand", path)?;
        self.read_dir_into_cache(path)?;
        self.expanded.insert(path.to_path_buf());
        Ok(())
    }

    pub fn refresh(&mut self) -> Result<(), String> {
        let Some(root) = self.root.clone() else {
            return Ok(());
        };
        self.children.clear();
        self.read_dir_into_cache(&root)?;

        let expanded: Vec<PathBuf> = self.expanded.iter().cloned().collect();
        for dir in expanded {
            if dir.is_dir() {
                let _ = self.read_dir_into_cache(&dir);
            } else {
                self.expanded.remove(&dir);
            }
        }
        if let Some(sel) = &self.selected
            && fs::symlink_metadata(sel).is_err()
        {
            self.selected = None;
        }
        Ok(())
    }

    pub fn visible_rows(&self) -> Vec<TreeRow> {
        let Some(root) = &self.root else {
            return Vec::new();
        };
        let mut rows = Vec::new();
        self.collect_rows(root, 0, &mut rows);
        rows
    }

    pub fn target_parent(&self) -> Option<PathBuf> {
        let root = self.root.as_ref()?;
        let Some(sel) = &self.selected else {
            return Some(root.clone());
        };
        if sel.is_dir() {
            Some(sel.clone())
        } else {
            Some(sel.parent().unwrap_or(root).to_path_buf())
        }
    }

    pub fn create_file(&mut self, name: &str) -> Result<PathBuf, String> {
        self.create_entry(name, false)
    }

    pub fn create_folder(&mut self, name: &str) -> Result<PathBuf, String> {
        self.create_entry(name, true)
    }

    pub fn rename(&mut self, target: &Path, new_name: &str) -> Result<PathBuf, String> {
        let root = self
            .root
            .clone()
            .ok_or_else(|| "no project open".to_string())?;
        if target == root {
            return Err("cannot rename project root".to_string());
        }
        if fs::symlink_metadata(target).is_err() {
            let _ = self.refresh();
            return Err(format!("item does not exist: {}", target.display()));
        }
        self.ensure_inside_root("rename", target)?;
        validate_windows_name(new_name)?;

        let parent = target
            .parent()
            .ok_or_else(|| "invalid target parent".to_string())?;
        let is_dir = target.is_dir();
        let dest = unique_path(parent, new_name, is_dir);
        fs::rename(target, &dest).map_err(|e| format!("rename failed: {e}"))?;

        if self.expanded.remove(target) {
            self.expanded.insert(dest.clone());
        }
        if self.selected.as_deref() == Some(target) {
            self.selected = Some(dest.clone());
        }
        self.refresh()?;
        Ok(dest)
    }

    pub fn delete(&mut self, target: &Path) -> Result<(), String> {
        let root = self
            .root
            .clone()
            .ok_or_else(|| "no project open".to_string())?;
        if target == root {
            return Err("cannot delete project root".to_string());
        }
        let meta = match fs::symlink_metadata(target) {
            Ok(m) => m,
            Err(_) => {
                let _ = self.refresh();
                return Err(format!("item does not exist: {}", target.display()));
            }
        };
        if meta.file_type().is_symlink() {
            let parent = target
                .parent()
                .ok_or_else(|| "invalid symlink parent".to_string())?;
            self.ensure_inside_root("delete", parent)?;
            remove_symlink(target)?;
        } else {
            self.ensure_inside_root("delete", target)?;
            if meta.is_dir() {
                fs::remove_dir_all(target).map_err(|e| format!("delete failed: {e}"))?;
            } else {
                fs::remove_file(target).map_err(|e| format!("delete failed: {e}"))?;
            }
        }

        self.expanded.remove(target);
        if self.selected.as_deref() == Some(target) {
            self.selected = None;
        }
        self.refresh()?;
        Ok(())
    }

    fn create_entry(&mut self, name: &str, is_dir: bool) -> Result<PathBuf, String> {
        validate_windows_name(name)?;
        let parent = self
            .target_parent()
            .ok_or_else(|| "no project open".to_string())?;
        let task = if is_dir { "create_folder" } else { "create_file" };
        self.ensure_inside_root(task, &parent)?;

        let dest = unique_path(&parent, name, is_dir);
        if is_dir {
            fs::create_dir(&dest).map_err(|e| format!("create folder failed: {e}"))?;
        } else {
            fs::File::create(&dest).map_err(|e| format!("create file failed: {e}"))?;
        }

        self.expanded.insert(parent);
        self.selected = Some(dest.clone());
        self.refresh()?;
        Ok(dest)
    }

    fn ensure_inside_root(&self, task: &str, path: &Path) -> Result<PathBuf, String> {
        let root = self
            .root
            .as_ref()
            .ok_or_else(|| "no project open".to_string())?;
        let canonical = fs::canonicalize(path).map_err(|_| {
            eprintln!("['{task}' - 'coding' - 'service.rs']: 'path outside project root'");
            "path outside project root".to_string()
        })?;
        if !canonical.starts_with(root) {
            eprintln!("['{task}' - 'coding' - 'service.rs']: 'path outside project root'");
            return Err("path outside project root".to_string());
        }
        Ok(canonical)
    }

    fn read_dir_into_cache(&mut self, dir: &Path) -> Result<(), String> {
        let read = fs::read_dir(dir)
            .map_err(|e| format!("cannot read directory {}: {e}", dir.display()))?;
        let mut list = Vec::new();
        for entry in read.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if name == ".git" {
                continue;
            }
            let path = entry.path();
            let is_dir = entry.file_type().map(|t| t.is_dir()).unwrap_or(false);
            list.push(TreeEntry { path, name, is_dir });
        }
        list.sort_by(|a, b| {
            b.is_dir
                .cmp(&a.is_dir)
                .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
        });
        self.children.insert(dir.to_path_buf(), list);
        Ok(())
    }

    fn collect_rows(&self, dir: &Path, depth: usize, out: &mut Vec<TreeRow>) {
        let Some(entries) = self.children.get(dir) else {
            return;
        };
        for entry in entries {
            let is_expanded = entry.is_dir && self.expanded.contains(&entry.path);
            out.push(TreeRow {
                path: entry.path.clone(),
                name: entry.name.clone(),
                is_dir: entry.is_dir,
                depth,
                is_expanded,
            });
            if is_expanded {
                self.collect_rows(&entry.path, depth + 1, out);
            }
        }
    }
}

fn remove_symlink(path: &Path) -> Result<(), String> {
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(_) => fs::remove_dir(path).map_err(|e| format!("delete symlink failed: {e}")),
    }
}

pub fn validate_windows_name(name: &str) -> Result<(), String> {
    if name.is_empty() || name == "." || name == ".." {
        return Err("invalid file name".to_string());
    }
    if name.ends_with(' ') || name.ends_with('.') {
        return Err("name cannot end with space or dot".to_string());
    }
    if name
        .chars()
        .any(|c| c < ' ' || matches!(c, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*'))
    {
        return Err("name contains invalid characters".to_string());
    }
    let stem = name.split('.').next().unwrap_or(name).to_ascii_uppercase();
    if is_reserved_windows_name(&stem) {
        return Err("name is reserved on Windows".to_string());
    }
    Ok(())
}

fn is_reserved_windows_name(upper_stem: &str) -> bool {
    matches!(
        upper_stem,
        "CON"
            | "PRN"
            | "AUX"
            | "NUL"
            | "COM1"
            | "COM2"
            | "COM3"
            | "COM4"
            | "COM5"
            | "COM6"
            | "COM7"
            | "COM8"
            | "COM9"
            | "LPT1"
            | "LPT2"
            | "LPT3"
            | "LPT4"
            | "LPT5"
            | "LPT6"
            | "LPT7"
            | "LPT8"
            | "LPT9"
    )
}

fn unique_path(parent: &Path, name: &str, is_dir: bool) -> PathBuf {
    let direct = parent.join(name);
    if fs::symlink_metadata(&direct).is_err() {
        return direct;
    }
    let (stem, ext) = split_name(name, is_dir);
    let mut n = 1usize;
    loop {
        let candidate_name = match ext {
            Some(e) => format!("{stem} ({n}).{e}"),
            None => format!("{stem} ({n})"),
        };
        let candidate = parent.join(candidate_name);
        if fs::symlink_metadata(&candidate).is_err() {
            return candidate;
        }
        n += 1;
    }
}

fn split_name(name: &str, is_dir: bool) -> (&str, Option<&str>) {
    if is_dir {
        return (name, None);
    }
    match name.rsplit_once('.') {
        Some((stem, ext)) if !stem.is_empty() && !ext.is_empty() => (stem, Some(ext)),
        _ => (name, None),
    }
}
