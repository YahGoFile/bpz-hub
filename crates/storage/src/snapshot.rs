//! "What grew": after each scan we keep a small summary of folder sizes, and
//! compare it with the previous one ("Downloads grew 12.4 GB since last week").

use crate::error::StorageError;
use crate::scan::{DirNode, ScanResult};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

const KEEP_PER_ROOT: usize = 6;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub root_path: String,
    pub taken_at: i64,
    pub total: u64,
    /// Folder path → size, for folders a few levels deep that matter.
    pub folders: BTreeMap<String, u64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Change {
    pub path: String,
    pub before: u64,
    pub after: u64,
    pub delta: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Growth {
    pub since: i64,
    pub total_delta: i64,
    pub changes: Vec<Change>,
}

impl Snapshot {
    pub fn from_scan(result: &ScanResult, max_depth: usize, min_size: u64) -> Snapshot {
        let mut folders = BTreeMap::new();
        fn walk(
            node: &DirNode,
            path: &Path,
            depth: usize,
            max_depth: usize,
            min_size: u64,
            out: &mut BTreeMap<String, u64>,
        ) {
            for child in &node.children {
                if child.size < min_size {
                    continue;
                }
                let child_path = path.join(&child.name);
                out.insert(child_path.display().to_string(), child.size);
                if depth < max_depth {
                    walk(child, &child_path, depth + 1, max_depth, min_size, out);
                }
            }
        }
        walk(
            &result.root,
            Path::new(&result.root_path),
            1,
            max_depth,
            min_size,
            &mut folders,
        );
        Snapshot {
            root_path: result.root_path.clone(),
            taken_at: result.finished_at,
            total: result.root.size,
            folders,
        }
    }
}

fn is_parent(parent: &str, child: &str) -> bool {
    child.len() > parent.len()
        && child.starts_with(parent)
        && matches!(child.as_bytes()[parent.len()], b'\\' | b'/')
}

/// Biggest changes first. A folder is left out when one of its sub-folders
/// explains most of its change (so "FiveM.app" doesn't repeat "server-cache").
pub fn diff(old: &Snapshot, new: &Snapshot, min_delta: u64) -> Growth {
    let mut all: Vec<Change> = Vec::new();
    let mut keys: Vec<&String> = old.folders.keys().chain(new.folders.keys()).collect();
    keys.sort();
    keys.dedup();
    for key in keys {
        let before = old.folders.get(key).copied().unwrap_or(0);
        let after = new.folders.get(key).copied().unwrap_or(0);
        let delta = after as i64 - before as i64;
        if delta.unsigned_abs() >= min_delta {
            all.push(Change {
                path: key.clone(),
                before,
                after,
                delta,
            });
        }
    }
    let explained: Vec<bool> = all
        .iter()
        .map(|parent| {
            all.iter().any(|child| {
                is_parent(&parent.path, &child.path)
                    && child.delta.signum() == parent.delta.signum()
                    && child.delta.abs() * 10 >= parent.delta.abs() * 8
            })
        })
        .collect();
    let mut changes: Vec<Change> = all
        .into_iter()
        .zip(explained)
        .filter(|(_, explained)| !explained)
        .map(|(change, _)| change)
        .collect();
    changes.sort_by_key(|item| std::cmp::Reverse(item.delta.abs()));
    changes.truncate(12);
    Growth {
        since: old.taken_at,
        total_delta: new.total as i64 - old.total as i64,
        changes,
    }
}

fn file_key(root: &str) -> String {
    root.chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect::<String>()
        .trim_matches('_')
        .to_lowercase()
}

pub struct SnapshotStore {
    dir: PathBuf,
}

impl SnapshotStore {
    pub fn open(dir: impl Into<PathBuf>) -> Result<Self, StorageError> {
        let dir = dir.into();
        fs::create_dir_all(&dir).map_err(|e| StorageError::io(&dir, e))?;
        Ok(SnapshotStore { dir })
    }

    fn files_for(&self, root: &str) -> Vec<(i64, PathBuf)> {
        let prefix = format!("{}-", file_key(root));
        let Ok(entries) = fs::read_dir(&self.dir) else {
            return Vec::new();
        };
        let mut files: Vec<(i64, PathBuf)> = entries
            .flatten()
            .filter_map(|entry| {
                let name = entry.file_name().to_string_lossy().into_owned();
                let stamp = name.strip_prefix(&prefix)?.strip_suffix(".json")?;
                Some((stamp.parse().ok()?, entry.path()))
            })
            .collect();
        files.sort_by_key(|(stamp, _)| *stamp);
        files
    }

    /// The newest saved snapshot for this drive/folder taken before `before`.
    pub fn latest_before(&self, root: &str, before: i64) -> Option<Snapshot> {
        self.files_for(root)
            .into_iter()
            .rev()
            .filter(|(stamp, _)| *stamp < before)
            .find_map(|(_, path)| {
                serde_json::from_str(&fs::read_to_string(path).ok()?).ok()
            })
    }

    pub fn save(&self, snapshot: &Snapshot) -> Result<(), StorageError> {
        let path = self.dir.join(format!(
            "{}-{}.json",
            file_key(&snapshot.root_path),
            snapshot.taken_at
        ));
        let text = serde_json::to_string(snapshot)
            .map_err(|e| StorageError::Refused(e.to_string()))?;
        fs::write(&path, text).map_err(|e| StorageError::io(&path, e))?;
        let files = self.files_for(&snapshot.root_path);
        if files.len() > KEEP_PER_ROOT {
            for (_, old) in &files[..files.len() - KEEP_PER_ROOT] {
                let _ = fs::remove_file(old);
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn snap(at: i64, total: u64, folders: &[(&str, u64)]) -> Snapshot {
        Snapshot {
            root_path: "C:\\".into(),
            taken_at: at,
            total,
            folders: folders.iter().map(|(k, v)| (k.to_string(), *v)).collect(),
        }
    }

    #[test]
    fn diff_shows_the_folder_that_actually_grew() {
        let old = snap(1, 100, &[
            ("C:\\Users", 50),
            ("C:\\Users\\Ray", 50),
            ("C:\\Users\\Ray\\Downloads", 10),
            ("C:\\Games", 40),
        ]);
        let new = snap(2, 130, &[
            ("C:\\Users", 80),
            ("C:\\Users\\Ray", 80),
            ("C:\\Users\\Ray\\Downloads", 40),
            ("C:\\Games", 40),
        ]);
        let growth = diff(&old, &new, 5);
        assert_eq!(growth.total_delta, 30);
        assert_eq!(growth.changes.len(), 1);
        assert_eq!(growth.changes[0].path, "C:\\Users\\Ray\\Downloads");
        assert_eq!(growth.changes[0].delta, 30);
    }

    #[test]
    fn new_and_removed_folders_count() {
        let old = snap(1, 100, &[("C:\\Old", 60)]);
        let new = snap(2, 90, &[("C:\\New", 50)]);
        let growth = diff(&old, &new, 5);
        let paths: Vec<&str> = growth.changes.iter().map(|c| c.path.as_str()).collect();
        assert_eq!(paths, vec!["C:\\Old", "C:\\New"]);
        assert_eq!(growth.changes[0].delta, -60);
    }

    #[test]
    fn store_keeps_the_newest_few() {
        let dir = tempfile::tempdir().unwrap();
        let store = SnapshotStore::open(dir.path()).unwrap();
        for at in 1..=8 {
            store.save(&snap(at, at as u64, &[])).unwrap();
        }
        assert_eq!(store.files_for("C:\\").len(), KEEP_PER_ROOT);
        assert_eq!(store.latest_before("C:\\", 8).unwrap().taken_at, 7);
        assert!(store.latest_before("D:\\", 8).is_none());
    }
}
