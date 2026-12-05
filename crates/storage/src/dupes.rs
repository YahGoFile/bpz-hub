//! Duplicate finder: same content, different place.
//!
//! Fast path first: group by size, then compare a quick fingerprint (start
//! and end of the file), and only fully hash files that still match.

use crate::error::StorageError;
use crate::util::unix_secs;
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

const SAMPLE: u64 = 64 * 1024;

#[derive(Debug, Clone)]
pub struct DupeOptions {
    pub roots: Vec<PathBuf>,
    /// Files smaller than this are ignored (default 1 MB).
    pub min_size: u64,
}

#[derive(Debug, Default)]
pub struct DupeProgress {
    /// 0 = listing files, 1 = quick compare, 2 = full compare.
    pub phase: AtomicU64,
    pub done: AtomicU64,
    pub total: AtomicU64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DupeFile {
    pub path: String,
    pub modified: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DupeGroup {
    pub size: u64,
    pub hash: String,
    /// Oldest first: the oldest copy is usually the "original".
    pub files: Vec<DupeFile>,
    /// Space freed by keeping just one copy.
    pub wasted: u64,
}

fn list_files(root: &Path, min_size: u64, cancel: &AtomicBool, out: &mut Vec<(PathBuf, u64, Option<i64>)>) {
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        if cancel.load(Ordering::Relaxed) {
            return;
        }
        let Ok(entries) = fs::read_dir(&dir) else { continue };
        for entry in entries.flatten() {
            let Ok(kind) = entry.file_type() else { continue };
            if kind.is_symlink() {
                continue;
            }
            if kind.is_dir() {
                stack.push(entry.path());
            } else if let Ok(meta) = entry.metadata() {
                if meta.len() >= min_size {
                    let modified = meta.modified().ok().and_then(unix_secs);
                    out.push((entry.path(), meta.len(), modified));
                }
            }
        }
    }
}

fn quick_fingerprint(path: &Path, size: u64) -> Option<[u8; 32]> {
    let mut file = File::open(path).ok()?;
    let mut hasher = blake3::Hasher::new();
    let mut buffer = vec![0u8; SAMPLE.min(size) as usize];
    file.read_exact(&mut buffer).ok()?;
    hasher.update(&buffer);
    if size > SAMPLE * 2 {
        file.seek(SeekFrom::End(-(SAMPLE as i64))).ok()?;
        file.read_exact(&mut buffer).ok()?;
        hasher.update(&buffer);
    }
    Some(*hasher.finalize().as_bytes())
}

fn full_hash(path: &Path, cancel: &AtomicBool) -> Option<[u8; 32]> {
    let mut file = File::open(path).ok()?;
    let mut hasher = blake3::Hasher::new();
    let mut buffer = vec![0u8; 1024 * 1024];
    loop {
        if cancel.load(Ordering::Relaxed) {
            return None;
        }
        let read = file.read(&mut buffer).ok()?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Some(*hasher.finalize().as_bytes())
}

type Listed = (PathBuf, u64, Option<i64>);

fn regroup<K, F>(groups: Vec<Vec<Listed>>, progress: &DupeProgress, key: F) -> Vec<Vec<Listed>>
where
    K: Eq + std::hash::Hash + Send,
    F: Fn(&Listed) -> Option<K> + Sync,
{
    let total: u64 = groups.iter().map(|g| g.len() as u64).sum();
    progress.total.store(total, Ordering::Relaxed);
    progress.done.store(0, Ordering::Relaxed);
    groups
        .into_par_iter()
        .flat_map(|group| {
            let mut by_key: HashMap<K, Vec<Listed>> = HashMap::new();
            for file in group {
                let found = key(&file);
                progress.done.fetch_add(1, Ordering::Relaxed);
                if let Some(found) = found {
                    by_key.entry(found).or_default().push(file);
                }
            }
            by_key
                .into_values()
                .filter(|g| g.len() > 1)
                .collect::<Vec<_>>()
        })
        .collect()
}

pub fn find_duplicates(
    options: &DupeOptions,
    cancel: &AtomicBool,
    progress: &DupeProgress,
) -> Result<Vec<DupeGroup>, StorageError> {
    progress.phase.store(0, Ordering::Relaxed);
    let mut files = Vec::new();
    let mut seen_roots = HashSet::new();
    for root in &options.roots {
        let key = crate::util::path_key(root);
        if seen_roots.insert(key) {
            list_files(root, options.min_size.max(1), cancel, &mut files);
        }
    }
    // Overlapping roots (Desktop inside OneDrive...) must not list a file twice.
    let mut unique = HashSet::new();
    files.retain(|(path, _, _)| unique.insert(crate::util::path_key(path)));

    let mut by_size: HashMap<u64, Vec<Listed>> = HashMap::new();
    for file in files {
        by_size.entry(file.1).or_default().push(file);
    }
    let candidates: Vec<Vec<Listed>> = by_size.into_values().filter(|g| g.len() > 1).collect();
    if cancel.load(Ordering::Relaxed) {
        return Err(StorageError::Cancelled);
    }

    progress.phase.store(1, Ordering::Relaxed);
    let quick = regroup(candidates, progress, |(path, size, _)| quick_fingerprint(path, *size));
    if cancel.load(Ordering::Relaxed) {
        return Err(StorageError::Cancelled);
    }

    progress.phase.store(2, Ordering::Relaxed);
    let full = regroup(quick, progress, |(path, _, _)| full_hash(path, cancel));
    if cancel.load(Ordering::Relaxed) {
        return Err(StorageError::Cancelled);
    }

    let mut groups: Vec<DupeGroup> = full
        .into_iter()
        .map(|mut group| {
            group.sort_by(|a, b| a.2.cmp(&b.2).then_with(|| a.0.cmp(&b.0)));
            let size = group[0].1;
            let hash = full_hash(&group[0].0, cancel)
                .map(|h| blake3::Hash::from(h).to_hex().to_string())
                .unwrap_or_default();
            DupeGroup {
                size,
                hash,
                wasted: size * (group.len() as u64 - 1),
                files: group
                    .into_iter()
                    .map(|(path, _, modified)| DupeFile {
                        path: path.display().to_string(),
                        modified,
                    })
                    .collect(),
            }
        })
        .collect();
    groups.sort_by_key(|item| std::cmp::Reverse(item.wasted));
    Ok(groups)
}

/// Checks a "delete these copies" request: at least one copy of every group
/// must be kept, and only files that are really in the group can be picked.
pub fn check_removal(group: &DupeGroup, remove: &[String]) -> Result<(), String> {
    let members: HashSet<String> = group
        .files
        .iter()
        .map(|f| crate::util::path_key(Path::new(&f.path)))
        .collect();
    let picked: HashSet<String> = remove
        .iter()
        .map(|p| crate::util::path_key(Path::new(p)))
        .collect();
    if !picked.is_subset(&members) {
        return Err("One of those files isn't part of this duplicate group.".into());
    }
    if picked.len() >= members.len() {
        return Err("Keep at least one copy.".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opts(root: &Path) -> DupeOptions {
        DupeOptions {
            roots: vec![root.to_path_buf()],
            min_size: 1,
        }
    }

    #[test]
    fn finds_true_duplicates_only() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fs::create_dir_all(root.join("a")).unwrap();
        fs::create_dir_all(root.join("b")).unwrap();
        let big: Vec<u8> = (0..300_000u32).map(|i| (i % 251) as u8).collect();
        fs::write(root.join("a/clip.mp4"), &big).unwrap();
        fs::write(root.join("b/clip (1).mp4"), &big).unwrap();
        // Same size and same start/end, different middle: not a duplicate.
        let mut tricky = big.clone();
        tricky[150_000] ^= 0xFF;
        fs::write(root.join("b/other.mp4"), &tricky).unwrap();
        fs::write(root.join("a/small.txt"), b"same").unwrap();
        fs::write(root.join("b/small.txt"), b"same").unwrap();

        let progress = DupeProgress::default();
        let groups = find_duplicates(&opts(root), &AtomicBool::new(false), &progress).unwrap();
        assert_eq!(groups.len(), 2);
        assert_eq!(groups[0].size, 300_000);
        assert_eq!(groups[0].files.len(), 2);
        assert_eq!(groups[0].wasted, 300_000);
        assert!(groups[0].files.iter().all(|f| !f.path.ends_with("other.mp4")));
        assert_eq!(groups[1].wasted, 4);
        assert_eq!(progress.phase.load(Ordering::Relaxed), 2);
    }

    #[test]
    fn overlapping_folders_do_not_double_count() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fs::create_dir_all(root.join("sub")).unwrap();
        fs::write(root.join("sub/one.bin"), b"abc").unwrap();
        let options = DupeOptions {
            roots: vec![root.to_path_buf(), root.join("sub")],
            min_size: 1,
        };
        let groups =
            find_duplicates(&options, &AtomicBool::new(false), &DupeProgress::default()).unwrap();
        assert!(groups.is_empty());
    }

    #[test]
    fn min_size_skips_small_files() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("a.txt"), b"same").unwrap();
        fs::write(dir.path().join("b.txt"), b"same").unwrap();
        let mut options = opts(dir.path());
        options.min_size = 1024;
        let groups =
            find_duplicates(&options, &AtomicBool::new(false), &DupeProgress::default()).unwrap();
        assert!(groups.is_empty());
    }

    #[test]
    fn removal_must_keep_one_copy() {
        let group = DupeGroup {
            size: 1,
            hash: "h".into(),
            wasted: 1,
            files: vec![
                DupeFile { path: "C:\\a.mp4".into(), modified: None },
                DupeFile { path: "C:\\b.mp4".into(), modified: None },
            ],
        };
        assert!(check_removal(&group, &["C:\\b.mp4".into()]).is_ok());
        assert!(check_removal(&group, &["c:/a.mp4".into(), "C:\\b.mp4".into()]).is_err());
        assert!(check_removal(&group, &["C:\\other.mp4".into()]).is_err());
    }

    #[test]
    fn cancel_stops_early() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("a.txt"), b"same").unwrap();
        let result = find_duplicates(&opts(dir.path()), &AtomicBool::new(true), &DupeProgress::default());
        assert!(matches!(result, Err(StorageError::Cancelled)));
    }
}
