//! FiveM mods and plugins with on/off switches and saved sets. "Off" moves the
//! file into FiveM.app\bpz-disabled, so turning it back on is a plain move back.

use crate::error::{HubError, Result};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

pub const KINDS: &[&str] = &["mods", "plugins"];
pub const DISABLED: &str = "bpz-disabled";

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
        assert!(app.join("bpz-disabled/mods/cars.rpf").exists());
        assert!(!list(app).iter().find(|m| m.id == "mods/cars.rpf").unwrap().enabled);

        let before = apply(app, &["mods/cars.rpf".to_string()]).unwrap();
        assert_eq!(before.len(), 3);
        let on: Vec<String> = list(app).into_iter().filter(|m| m.enabled).map(|m| m.id).collect();
        assert_eq!(on, vec!["mods/cars.rpf"]);
        apply(app, &before).unwrap();
        assert_eq!(list(app).iter().filter(|m| m.enabled).count(), 3, "undo restores the old set");

        assert!(set_enabled(app, "../evil", true).is_err());
        assert!(set_enabled(app, "mods/../../x", true).is_err());
    }
}
