//! FiveM mods and plugins with on/off switches and saved sets. "Off" moves the
//! file into FiveM.app\wain-disabled, so turning it back on is a plain move back.

use crate::error::{HubError, Result};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

pub const KINDS: &[&str] = &["mods", "plugins"];
pub const DISABLED: &str = "wain-disabled";

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ModItem {
    /// "mods/Real Cars.rpf" (same id on or off).
    pub id: String,
    pub kind: String,
    pub name: String,
    pub size: u64,
    pub modified: i64,
    pub enabled: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ModSets {
    /// set name -> mod ids that are on in that set
    pub sets: BTreeMap<String, Vec<String>>,
    pub active: Option<String>,
}

fn size_of(path: &Path) -> u64 {
    match fs::symlink_metadata(path) {
        Ok(m) if m.is_dir() => fs::read_dir(path).map(|e| e.flatten().map(|e| size_of(&e.path())).sum()).unwrap_or(0),
        Ok(m) => m.len(),
        Err(_) => 0,
    }
}

/// Modified time in seconds (shared with the crash doctor).
pub fn list_modified(path: &Path) -> i64 {
    modified(path)
}

fn modified(path: &Path) -> i64 {
    fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

pub fn list(app: &Path) -> Vec<ModItem> {
    let mut out = Vec::new();
    for kind in KINDS {
        for (base, enabled) in [(app.join(kind), true), (app.join(DISABLED).join(kind), false)] {
            let Ok(entries) = fs::read_dir(&base) else { continue };
            for e in entries.flatten() {
                let name = e.file_name().to_string_lossy().to_string();
                if name.starts_with('.') || name.eq_ignore_ascii_case("desktop.ini") {
                    continue;
                }
                out.push(ModItem { id: format!("{kind}/{name}"), kind: kind.to_string(), name, size: size_of(&e.path()), modified: modified(&e.path()), enabled });
            }
        }
    }
    out.sort_by(|a, b| a.kind.cmp(&b.kind).then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase())));
    out
}

fn paths(app: &Path, id: &str) -> Result<(PathBuf, PathBuf)> {
    let (kind, name) = id.split_once('/').ok_or_else(|| HubError::msg("Unknown mod."))?;
    if !KINDS.contains(&kind) || name.contains('/') || name.contains('\\') || name.contains("..") {
        return Err(HubError::msg("Unknown mod."));
    }
    Ok((app.join(kind).join(name), app.join(DISABLED).join(kind).join(name)))
}

pub fn set_enabled(app: &Path, id: &str, enabled: bool) -> Result<()> {
    let (on, off) = paths(app, id)?;
    let (from, to) = if enabled { (off, on) } else { (on, off) };
    if !from.exists() {
        return if to.exists() { Ok(()) } else { Err(HubError::msg(format!("{id} isn't there any more."))) };
    }
    if to.exists() {
        return Err(HubError::msg(format!("There's already a copy of {id} in the other place. Remove one first.")));
    }
    if let Some(parent) = to.parent() {
        fs::create_dir_all(parent).map_err(|e| HubError::io("Couldn't create the folder", e))?;
    }
    fs::rename(&from, &to).map_err(|e| HubError::io(format!("Couldn't move {id} (is FiveM open?)"), e))
}

/// Turns on exactly the mods in `wanted`. Returns what was on before (for Undo).
pub fn apply(app: &Path, wanted: &[String]) -> Result<Vec<String>> {
    let items = list(app);
    let before: Vec<String> = items.iter().filter(|m| m.enabled).map(|m| m.id.clone()).collect();
    let mut errors = Vec::new();
    for item in &items {
        let want = wanted.contains(&item.id);
        if want != item.enabled {
            if let Err(e) = set_enabled(app, &item.id, want) {
                errors.push(e.to_string());
            }
        }
    }
    if errors.is_empty() {
        Ok(before)
    } else {
        Err(HubError::msg(errors.join(" ")))
    }
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Backup {
    pub id: String,
    pub created: i64,
    pub size: u64,
    pub items: usize,
}

fn copy_dir(from: &Path, to: &Path) -> std::io::Result<usize> {
    fs::create_dir_all(to)?;
    let mut n = 0;
    for e in fs::read_dir(from)?.flatten() {
        let target = to.join(e.file_name());
        if e.file_type()?.is_dir() {
            n += copy_dir(&e.path(), &target)?;
        } else {
            fs::copy(e.path(), &target)?;
            n += 1;
        }
    }
    Ok(n)
}

/// Copies mods, plugins and turned-off mods into `backups/<time>`. Keeps the newest `keep`.
pub fn backup(app: &Path, backups: &Path, keep: usize) -> Result<Backup> {
    let created = crate::now_secs();
    let id = format!("mods-{created}");
    let dir = backups.join(&id);
    let mut items = 0;
    for part in ["mods", "plugins", DISABLED] {
        let from = app.join(part);
        if from.is_dir() {
            items += copy_dir(&from, &dir.join(part)).map_err(|e| HubError::io("Couldn't back up the mods (is the drive full?)", e))?;
        }
    }
    let mut all = list_backups(backups);
    while all.len() > keep {
        if let Some(old) = all.pop() {
            let _ = fs::remove_dir_all(backups.join(&old.id));
        }
    }
    Ok(Backup { id, created, size: size_of(&dir), items })
}

/// Newest first.
pub fn list_backups(backups: &Path) -> Vec<Backup> {
    let mut out: Vec<Backup> = fs::read_dir(backups)
        .map(|e| {
            e.flatten()
                .filter_map(|e| {
                    let id = e.file_name().to_string_lossy().to_string();
                    let created = id.strip_prefix("mods-")?.parse().ok()?;
                    Some(Backup { size: size_of(&e.path()), items: 0, created, id })
                })
                .collect()
        })
        .unwrap_or_default();
    out.sort_by_key(|b| std::cmp::Reverse(b.created));
    out
}

/// Puts a backup back. The current mods are backed up first, so this is undoable too.
pub fn restore_backup(app: &Path, backups: &Path, id: &str) -> Result<Backup> {
    if !id.starts_with("mods-") || id.contains(['/', '\\', '.']) {
        return Err(HubError::msg("Unknown backup."));
    }
    let source = backups.join(id);
    if !source.is_dir() {
        return Err(HubError::msg("That backup isn't there any more."));
    }
    let safety = backup(app, backups, usize::MAX)?;
    for part in ["mods", "plugins", DISABLED] {
        let target = app.join(part);
        if target.exists() {
            fs::remove_dir_all(&target).map_err(|e| HubError::io(format!("Couldn't clear {part} (is FiveM open?)"), e))?;
        }
        let from = source.join(part);
        if from.is_dir() {
            copy_dir(&from, &target).map_err(|e| HubError::io("Couldn't restore the backup", e))?;
        }
    }
    Ok(safety)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toggles_and_applies_sets() {
        let dir = tempfile::tempdir().unwrap();
        let app = dir.path();
        fs::create_dir_all(app.join("mods")).unwrap();
        fs::create_dir_all(app.join("plugins/reshade-shaders")).unwrap();
        fs::write(app.join("mods/cars.rpf"), vec![0u8; 100]).unwrap();
        fs::write(app.join("mods/sounds.rpf"), vec![0u8; 50]).unwrap();
        fs::write(app.join("plugins/dxgi.dll"), b"x").unwrap();
        fs::write(app.join("plugins/reshade-shaders/a.fx"), vec![0u8; 10]).unwrap();

        let items = list(app);
        assert_eq!(items.len(), 4);
        assert_eq!(items.iter().find(|m| m.name == "reshade-shaders").unwrap().size, 10);

        set_enabled(app, "mods/cars.rpf", false).unwrap();
        assert!(app.join("wain-disabled/mods/cars.rpf").exists());
        assert!(!list(app).iter().find(|m| m.id == "mods/cars.rpf").unwrap().enabled);

        let before = apply(app, &["mods/cars.rpf".to_string()]).unwrap();
        assert_eq!(before.len(), 3);
        let on: Vec<String> = list(app).into_iter().filter(|m| m.enabled).map(|m| m.id).collect();
        assert_eq!(on, vec!["mods/cars.rpf"]);
        apply(app, &before).unwrap();
        assert_eq!(list(app).iter().filter(|m| m.enabled).count(), 3, "undo restores the old set");

        assert!(set_enabled(app, "../evil", true).is_err());

        // Backups: copy, change, restore.
        let backups = dir.path().join("backups");
        let first = backup(app, &backups, 5).unwrap();
        assert_eq!(first.items, 4);
        fs::remove_file(app.join("mods/sounds.rpf")).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(1100));
        let safety = restore_backup(app, &backups, &first.id).unwrap();
        assert!(app.join("mods/sounds.rpf").exists(), "restored");
        assert_eq!(list_backups(&backups).len(), 2, "the state before restoring was kept too");
        assert_ne!(safety.id, first.id);
        assert!(restore_backup(app, &backups, "../x").is_err());
        assert!(set_enabled(app, "mods/../../x", true).is_err());
    }
}
