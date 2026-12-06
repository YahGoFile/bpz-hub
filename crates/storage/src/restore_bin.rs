//! Wain Hub's restore bin: clean-ups move things here for 24 hours instead of
//! deleting them, so every clean-up has a real Undo.
//!
//! Moving is a rename on the same drive, so it's instant whatever the size.
//! Each clean-up is one "batch" folder with a `manifest.json` that records
//! where every item came from.

use crate::error::StorageError;
use crate::util::now_secs;
use serde::{Deserialize, Serialize};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

pub const DEFAULT_KEEP_SECS: i64 = 24 * 60 * 60;
const MANIFEST: &str = "manifest.json";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BinItem {
    pub original: String,
    pub stored: String,
    pub bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Batch {
    pub id: String,
    pub label: String,
    pub created: i64,
    pub items: Vec<BinItem>,
    pub bytes: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RestoreReport {
    pub restored: u64,
    pub restored_bytes: u64,
    /// Items that came back next to a newer copy, under a "(restored)" name.
    pub renamed: Vec<String>,
    pub failed: Vec<String>,
}

#[derive(Debug)]
pub enum StashError {
    /// A program has the file open (e.g. FiveM is running).
    InUse,
    /// Different drive: moving would mean copying, which we don't do.
    OtherDrive,
    Other(io::Error),
}

#[derive(Debug, Clone)]
pub struct RestoreBin {
    root: PathBuf,
}

pub struct BatchWriter {
    batch: Batch,
    dir: PathBuf,
}

fn is_in_use(error: &io::Error) -> bool {
    // Windows: ERROR_SHARING_VIOLATION (32) / ERROR_LOCK_VIOLATION (33) / access denied (5)
    matches!(error.raw_os_error(), Some(32) | Some(33) | Some(5))
        || error.kind() == io::ErrorKind::PermissionDenied
}

fn is_cross_device(error: &io::Error) -> bool {
    // Windows: ERROR_NOT_SAME_DEVICE (17). Unix: EXDEV (18).
    matches!(error.raw_os_error(), Some(17) | Some(18)) || error.kind() == io::ErrorKind::CrossesDevices
}

/// Picks a free name next to `wanted` (`file (restored).txt`, `file (restored 2).txt`).
pub fn free_name(wanted: &Path) -> PathBuf {
    if !wanted.exists() {
        return wanted.to_path_buf();
    }
    let parent = wanted.parent().map(Path::to_path_buf).unwrap_or_default();
    let stem = wanted
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let ext = wanted
        .extension()
        .map(|e| format!(".{}", e.to_string_lossy()))
        .unwrap_or_default();
    for n in 1.. {
        let label = if n == 1 {
            " (restored)".to_string()
        } else {
            format!(" (restored {n})")
        };
        let candidate = parent.join(format!("{stem}{label}{ext}"));
        if !candidate.exists() {
            return candidate;
        }
    }
    unreachable!()
}

impl RestoreBin {
    pub fn open(root: impl Into<PathBuf>) -> Result<Self, StorageError> {
        let root = root.into();
        fs::create_dir_all(&root).map_err(|e| StorageError::io(&root, e))?;
        Ok(RestoreBin { root })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn begin(&self, label: &str, now: i64) -> Result<BatchWriter, StorageError> {
        let mut n = 0;
        let (id, dir) = loop {
            let id = if n == 0 {
                format!("{now}")
            } else {
                format!("{now}-{n}")
            };
            let dir = self.root.join(&id);
            if !dir.exists() {
                break (id, dir);
            }
            n += 1;
        };
        fs::create_dir_all(&dir).map_err(|e| StorageError::io(&dir, e))?;
        Ok(BatchWriter {
            batch: Batch {
                id,
                label: label.to_string(),
                created: now,
                items: Vec::new(),
                bytes: 0,
            },
            dir,
        })
    }

    pub fn list(&self) -> Vec<Batch> {
        let Ok(entries) = fs::read_dir(&self.root) else {
            return Vec::new();
        };
        let mut batches: Vec<Batch> = entries
            .flatten()
            .filter_map(|entry| {
                let text = fs::read_to_string(entry.path().join(MANIFEST)).ok()?;
                serde_json::from_str(&text).ok()
            })
            .collect();
        batches.sort_by_key(|item| std::cmp::Reverse(item.created));
        batches
    }

    pub fn restore(&self, id: &str) -> Result<RestoreReport, StorageError> {
        if id.contains(['/', '\\']) || id.contains("..") {
            return Err(StorageError::Refused("That restore id isn't valid.".into()));
        }
        let dir = self.root.join(id);
        let text = fs::read_to_string(dir.join(MANIFEST))
            .map_err(|_| StorageError::NotFound(format!("clean-up {id}")))?;
        let batch: Batch = serde_json::from_str(&text)
            .map_err(|e| StorageError::Refused(format!("The restore record is damaged: {e}")))?;

        let mut report = RestoreReport::default();
        for item in &batch.items {
            let stored = PathBuf::from(&item.stored);
            if !crate::util::is_inside(&stored, &dir) {
                report.failed.push(item.original.clone());
                continue;
            }
            let wanted = PathBuf::from(&item.original);
            let target = free_name(&wanted);
            if let Some(parent) = target.parent() {
                let _ = fs::create_dir_all(parent);
            }
            match fs::rename(&stored, &target) {
                Ok(()) => {
                    report.restored += 1;
                    report.restored_bytes += item.bytes;
                    if target != wanted {
                        report.renamed.push(target.display().to_string());
                    }
                }
                Err(_) => report.failed.push(item.original.clone()),
            }
        }
        if report.failed.is_empty() {
            let _ = fs::remove_dir_all(&dir);
        }
        Ok(report)
    }

    /// Deletes batches older than `keep_secs`. Returns the bytes freed.
    pub fn purge_older_than(&self, now: i64, keep_secs: i64) -> u64 {
        let mut freed = 0;
        for batch in self.list() {
            if now - batch.created >= keep_secs
                && fs::remove_dir_all(self.root.join(&batch.id)).is_ok()
            {
                freed += batch.bytes;
            }
        }
        freed
    }
}

impl BatchWriter {
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    pub fn bytes(&self) -> u64 {
        self.batch.bytes
    }

    /// Moves `path` into this batch. `bytes` is its measured size.
    pub fn stash(&mut self, path: &Path, bytes: u64) -> Result<(), StashError> {
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "item".into());
        let stored = self
            .dir
            .join(format!("{:05}_{name}", self.batch.items.len()));
        match fs::rename(path, &stored) {
            Ok(()) => {
                self.batch.items.push(BinItem {
                    original: path.display().to_string(),
                    stored: stored.display().to_string(),
                    bytes,
                });
                self.batch.bytes += bytes;
                // Write as we go, so a crash mid-clean can still be undone.
                let _ = self.write_manifest();
                Ok(())
            }
            Err(error) if is_cross_device(&error) => Err(StashError::OtherDrive),
            Err(error) if is_in_use(&error) => Err(StashError::InUse),
            Err(error) => Err(StashError::Other(error)),
        }
    }

    fn write_manifest(&self) -> io::Result<()> {
        let text = serde_json::to_string_pretty(&self.batch).map_err(io::Error::other)?;
        fs::write(self.dir.join(MANIFEST), text)
    }

    pub fn finish(self) -> Result<Option<Batch>, StorageError> {
        if self.batch.items.is_empty() {
            let _ = fs::remove_dir_all(&self.dir);
            return Ok(None);
        }
        self.write_manifest()
            .map_err(|e| StorageError::io(&self.dir, e))?;
        Ok(Some(self.batch))
    }
}

/// Convenience: when the bin is on another drive than the file, use a hidden
/// `.wain-restore` folder at that drive's root instead (still instant).
pub fn bin_root_for(path: &Path, default_root: &Path) -> PathBuf {
    match (crate::util::drive_of(path), crate::util::drive_of(default_root)) {
        (Some(file_drive), Some(bin_drive)) if file_drive != bin_drive => {
            PathBuf::from(format!("{}\\.wain-restore", file_drive.to_uppercase()))
        }
        _ => default_root.to_path_buf(),
    }
}

pub fn now() -> i64 {
    now_secs()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stash_then_restore_puts_everything_back() {
        let dir = tempfile::tempdir().unwrap();
        let cache = dir.path().join("cache");
        fs::create_dir_all(cache.join("sub")).unwrap();
        fs::write(cache.join("a.bin"), b"aaaa").unwrap();
        fs::write(cache.join("sub/b.bin"), b"bb").unwrap();

        let bin = RestoreBin::open(dir.path().join("bin")).unwrap();
        let mut batch = bin.begin("Clear FiveM cache", 1_000).unwrap();
        batch.stash(&cache.join("a.bin"), 4).unwrap();
        batch.stash(&cache.join("sub"), 2).unwrap();
        let batch = batch.finish().unwrap().unwrap();

        assert_eq!(batch.bytes, 6);
        assert!(!cache.join("a.bin").exists());
        assert!(!cache.join("sub").exists());
        assert_eq!(bin.list().len(), 1);

        let report = bin.restore(&batch.id).unwrap();
        assert_eq!(report.restored, 2);
        assert!(report.failed.is_empty());
        assert_eq!(fs::read(cache.join("a.bin")).unwrap(), b"aaaa");
        assert_eq!(fs::read(cache.join("sub/b.bin")).unwrap(), b"bb");
        assert!(bin.list().is_empty());
    }

    #[test]
    fn restore_never_overwrites_a_newer_file() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("settings.xml");
        fs::write(&file, b"old").unwrap();
        let bin = RestoreBin::open(dir.path().join("bin")).unwrap();
        let mut batch = bin.begin("test", 5).unwrap();
        batch.stash(&file, 3).unwrap();
        let batch = batch.finish().unwrap().unwrap();

        fs::write(&file, b"new").unwrap();
        let report = bin.restore(&batch.id).unwrap();
        assert_eq!(fs::read(&file).unwrap(), b"new");
        assert_eq!(report.renamed.len(), 1);
        assert!(report.renamed[0].ends_with("settings (restored).xml"));
    }

    #[test]
    fn empty_batches_leave_nothing_behind() {
        let dir = tempfile::tempdir().unwrap();
        let bin = RestoreBin::open(dir.path().join("bin")).unwrap();
        let batch = bin.begin("nothing", 1).unwrap();
        assert!(batch.finish().unwrap().is_none());
        assert_eq!(fs::read_dir(bin.root()).unwrap().count(), 0);
    }

    #[test]
    fn purge_only_removes_old_batches() {
        let dir = tempfile::tempdir().unwrap();
        let bin = RestoreBin::open(dir.path().join("bin")).unwrap();
        for (name, when) in [("old.txt", 0), ("new.txt", 90_000)] {
            let file = dir.path().join(name);
            fs::write(&file, b"12345").unwrap();
            let mut batch = bin.begin(name, when).unwrap();
            batch.stash(&file, 5).unwrap();
            batch.finish().unwrap();
        }
        let freed = bin.purge_older_than(100_000, DEFAULT_KEEP_SECS);
        assert_eq!(freed, 5);
        assert_eq!(bin.list().len(), 1);
        assert_eq!(bin.list()[0].label, "new.txt");
    }

    #[test]
    fn bad_ids_are_refused() {
        let dir = tempfile::tempdir().unwrap();
        let bin = RestoreBin::open(dir.path()).unwrap();
        assert!(bin.restore("../etc").is_err());
        assert!(matches!(bin.restore("123"), Err(StorageError::NotFound(_))));
    }

    #[test]
    fn other_drives_get_their_own_bin() {
        let default = Path::new("C:\\Users\\Ray\\AppData\\Local\\Wain Hub\\restore-bin");
        assert_eq!(
            bin_root_for(Path::new("D:\\SteamLibrary\\x"), default),
            PathBuf::from("D:\\.wain-restore")
        );
        assert_eq!(bin_root_for(Path::new("c:\\Temp\\x"), default), default);
    }
}
