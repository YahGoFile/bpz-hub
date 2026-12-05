//! Every Space Finder action is written to a small log, which feeds the
//! app-wide Undo history (Optimize › Undo history).

use crate::error::StorageError;
use serde::{Deserialize, Serialize};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryEntry {
    pub at: i64,
    /// "clean", "restore", "trash", "recycle-restore", "recycle-delete", "recycle-empty"
    pub action: String,
    pub summary: String,
    pub bytes: u64,
    /// Restore-bin batches this action can be undone with.
    #[serde(default)]
    pub batch_ids: Vec<String>,
    pub undoable: bool,
}

pub fn append(path: &Path, entry: &HistoryEntry) -> Result<(), StorageError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| StorageError::io(parent, e))?;
    }
    let mut line = serde_json::to_string(entry).map_err(|e| StorageError::Refused(e.to_string()))?;
    line.push('\n');
    OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .and_then(|mut file| file.write_all(line.as_bytes()))
        .map_err(|e| StorageError::io(path, e))
}

/// Newest first. Damaged lines are skipped, not fatal.
pub fn read(path: &Path, limit: usize) -> Vec<HistoryEntry> {
    let Ok(text) = fs::read_to_string(path) else {
        return Vec::new();
    };
    let mut entries: Vec<HistoryEntry> = text
        .lines()
        .filter_map(|line| serde_json::from_str(line).ok())
        .collect();
    entries.reverse();
    entries.truncate(limit);
    entries
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn appends_and_reads_newest_first() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("logs/history.jsonl");
        for (at, action) in [(1, "clean"), (2, "trash")] {
            append(
                &file,
                &HistoryEntry {
                    at,
                    action: action.into(),
                    summary: "x".into(),
                    bytes: 10,
                    batch_ids: vec![],
                    undoable: true,
                },
            )
            .unwrap();
        }
        fs::OpenOptions::new()
            .append(true)
            .open(&file)
            .unwrap()
            .write_all(b"not json\n")
            .unwrap();
        let entries = read(&file, 10);
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].action, "trash");
    }
}
