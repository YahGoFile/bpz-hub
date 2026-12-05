//! Advanced Recycle Bin: see every deleted item with where it came from, when
//! it was deleted and how big it is, then restore or delete items one by one.
//!
//! Reading and restoring use plain file operations on the `$Recycle.Bin`
//! folders (so they're tested on any OS). Finding the folders and asking
//! Windows for totals or a full empty live in `crate::win`.

pub mod info_file;

use crate::category::Category;
use crate::error::StorageError;
use crate::restore_bin::free_name;
use crate::rules::measure;
use crate::util::{extension_of, is_inside};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecycleItem {
    /// Full path of the `$I` file. Stable while the item is in the bin.
    pub id: String,
    pub drive: String,
    pub name: String,
    pub original_path: String,
    pub original_folder: String,
    pub deleted_at: Option<i64>,
    pub size: u64,
    pub is_folder: bool,
    pub category: Category,
    /// Full path of the `$R` file or folder holding the data.
    pub data_path: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BinSummary {
    pub items: u64,
    pub bytes: u64,
    pub oldest: Option<i64>,
    pub older_than_30_days_bytes: u64,
    pub older_than_30_days_items: u64,
    pub biggest: Option<RecycleItem>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemReport {
    pub done: u64,
    pub bytes: u64,
    /// Items that came back under a "(restored)" name because the original
    /// spot was taken.
    pub renamed: Vec<String>,
    pub failed: Vec<String>,
}

fn name_has_prefix(path: &Path, prefix: &str) -> bool {
    path.file_name()
        .map(|n| n.to_string_lossy().to_uppercase().starts_with(prefix))
        .unwrap_or(false)
}

/// Reads one user's `$Recycle.Bin\<SID>` folder.
pub fn read_bin_folder(folder: &Path, drive: &str) -> Vec<RecycleItem> {
    let Ok(entries) = fs::read_dir(folder) else {
        return Vec::new();
    };
    let mut items = Vec::new();
    for entry in entries.flatten() {
        let info_name = entry.file_name().to_string_lossy().into_owned();
        if !info_name.to_uppercase().starts_with("$I") {
            continue;
        }
        let Ok(bytes) = fs::read(entry.path()) else {
            continue;
        };
        let Ok(record) = info_file::parse(&bytes) else {
            continue;
        };
        let data_path = folder.join(format!("$R{}", &info_name[2..]));
        let Ok(meta) = fs::symlink_metadata(&data_path) else {
            // Orphaned $I file: Windows doesn't show these either.
            continue;
        };
        let is_folder = meta.is_dir();
        let size = if is_folder {
            measure(&data_path).bytes
        } else {
            meta.len()
        };
        let name = record
            .original_path
            .rsplit(['\\', '/'])
            .next()
            .unwrap_or(&record.original_path)
            .to_string();
        let original_folder = record
            .original_path
            .rsplit_once(['\\', '/'])
            .map(|(folder, _)| folder.to_string())
            .unwrap_or_default();
        let category = if is_folder {
            Category::Other
        } else {
            Category::from_extension(extension_of(&name).as_deref())
        };
        items.push(RecycleItem {
            id: entry.path().display().to_string(),
            drive: drive.to_string(),
            name,
            original_path: record.original_path,
            original_folder,
            deleted_at: record.deleted_at,
            size,
            is_folder,
            category,
            data_path: data_path.display().to_string(),
        });
    }
    items.sort_by_key(|item| std::cmp::Reverse(item.deleted_at));
    items
}

pub fn summarize(items: &[RecycleItem], now: i64) -> BinSummary {
    let cutoff = now - 30 * 86_400;
    let mut summary = BinSummary::default();
    for item in items {
        summary.items += 1;
        summary.bytes += item.size;
        if let Some(at) = item.deleted_at {
            summary.oldest = Some(summary.oldest.map_or(at, |o: i64| o.min(at)));
            if at < cutoff {
                summary.older_than_30_days_bytes += item.size;
                summary.older_than_30_days_items += 1;
            }
        }
        if summary.biggest.as_ref().is_none_or(|b| item.size > b.size) {
            summary.biggest = Some(item.clone());
        }
    }
    summary
}

/// Items deleted more than `days` ago.
pub fn older_than(items: &[RecycleItem], days: u32, now: i64) -> Vec<RecycleItem> {
    let cutoff = now - i64::from(days) * 86_400;
    items
        .iter()
        .filter(|item| item.deleted_at.is_some_and(|at| at < cutoff))
        .cloned()
        .collect()
}

/// An item may only be touched if both of its files really are a `$I`/`$R`
/// pair inside one of the user's Recycle Bin folders.
fn check_item(item: &RecycleItem, bins: &[PathBuf]) -> Result<(PathBuf, PathBuf), String> {
    let info = PathBuf::from(&item.id);
    let data = PathBuf::from(&item.data_path);
    let in_bin = bins.iter().any(|bin| {
        info.parent().is_some_and(|p| crate::util::path_key(p) == crate::util::path_key(bin))
            && data.parent().is_some_and(|p| crate::util::path_key(p) == crate::util::path_key(bin))
    });
    if !in_bin || !name_has_prefix(&info, "$I") || !name_has_prefix(&data, "$R") {
        return Err(format!("{} isn't in your Recycle Bin.", item.name));
    }
    Ok((info, data))
}

pub fn restore(items: &[RecycleItem], bins: &[PathBuf]) -> ItemReport {
    let mut report = ItemReport::default();
    for item in items {
        let (info, data) = match check_item(item, bins) {
            Ok(pair) => pair,
            Err(reason) => {
                report.failed.push(reason);
                continue;
            }
        };
        let wanted = PathBuf::from(&item.original_path);
        let target = free_name(&wanted);
        if let Some(parent) = target.parent() {
            let _ = fs::create_dir_all(parent);
        }
        match fs::rename(&data, &target) {
            Ok(()) => {
                let _ = fs::remove_file(&info);
                report.done += 1;
                report.bytes += item.size;
                if target != wanted {
                    report.renamed.push(target.display().to_string());
                }
            }
            Err(error) => report.failed.push(format!("{}: {error}", item.name)),
        }
    }
    report
}

/// Permanently deletes the chosen items. Can't be undone (the UI says so).
pub fn delete_forever(items: &[RecycleItem], bins: &[PathBuf]) -> ItemReport {
    let mut report = ItemReport::default();
    for item in items {
        let (info, data) = match check_item(item, bins) {
            Ok(pair) => pair,
            Err(reason) => {
                report.failed.push(reason);
                continue;
            }
        };
        let removed = if data.is_dir() {
            fs::remove_dir_all(&data)
        } else {
            fs::remove_file(&data)
        };
        match removed {
            Ok(()) => {
                let _ = fs::remove_file(&info);
                report.done += 1;
                report.bytes += item.size;
            }
            Err(error) => report.failed.push(format!("{}: {error}", item.name)),
        }
    }
    report
}

/// The current user's Recycle Bin folders on every drive.
pub fn user_bin_folders() -> Vec<(String, PathBuf)> {
    crate::win::user_recycle_bin_folders()
}

/// Every item in the current user's Recycle Bin, newest first.
pub fn list_all() -> Vec<RecycleItem> {
    let mut items: Vec<RecycleItem> = user_bin_folders()
        .iter()
        .flat_map(|(drive, folder)| read_bin_folder(folder, drive))
        .collect();
    items.sort_by_key(|item| std::cmp::Reverse(item.deleted_at));
    items
}

/// Empties the whole Recycle Bin (all drives) the way Windows does.
pub fn empty_all() -> Result<(), StorageError> {
    crate::win::empty_recycle_bin()
}

pub fn is_bin_folder(path: &Path, bins: &[PathBuf]) -> bool {
    bins.iter().any(|bin| is_inside(path, bin))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn add_item(bin: &Path, code: &str, original: &str, deleted_at: i64, data: &[u8]) {
        fs::write(
            bin.join(format!("$I{code}")),
            info_file::encode_v2(data.len() as u64, deleted_at, original),
        )
        .unwrap();
        fs::write(bin.join(format!("$R{code}")), data).unwrap();
    }

    #[test]
    fn lists_items_with_where_they_came_from() {
        let dir = tempfile::tempdir().unwrap();
        let bin = dir.path().join("$Recycle.Bin").join("S-1-5-21-1");
        fs::create_dir_all(&bin).unwrap();
        add_item(&bin, "AB12CD.mp4", "C:\\Users\\Ray\\Videos\\clip.mp4", 1_700_000_000, b"video");
        add_item(&bin, "EF34GH.txt", "C:\\Users\\Ray\\notes.txt", 1_759_000_000, b"hi");
        fs::write(bin.join("$IORPHAN.txt"), info_file::encode_v2(1, 1, "C:\\gone.txt")).unwrap();
        fs::write(bin.join("desktop.ini"), b"[.ShellClassInfo]").unwrap();
        let folder = bin.join("$RFOLDER1");
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("a.bin"), vec![0u8; 100]).unwrap();
        fs::write(
            bin.join("$IFOLDER1"),
            info_file::encode_v2(100, 1_720_000_000, "D:\\Mods\\old-pack"),
        )
        .unwrap();

        let items = read_bin_folder(&bin, "C:");
        assert_eq!(items.len(), 3, "orphans and desktop.ini are skipped");
        assert_eq!(items[0].name, "notes.txt", "newest first");
        let clip = items.iter().find(|i| i.name == "clip.mp4").unwrap();
        assert_eq!(clip.original_folder, "C:\\Users\\Ray\\Videos");
        assert_eq!(clip.category, Category::Video);
        assert_eq!(clip.size, 5);
        let pack = items.iter().find(|i| i.is_folder).unwrap();
        assert_eq!(pack.size, 100);

        let summary = summarize(&items, 1_760_000_000);
        assert_eq!(summary.items, 3);
        assert_eq!(summary.bytes, 107);
        assert_eq!(summary.oldest, Some(1_700_000_000));
        assert_eq!(summary.biggest.unwrap().name, "old-pack");
        assert_eq!(older_than(&items, 30, 1_760_000_000).len(), 2);
    }

    #[test]
    fn restore_puts_files_back_and_never_overwrites() {
        let dir = tempfile::tempdir().unwrap();
        let bin = dir.path().join("bin");
        fs::create_dir_all(&bin).unwrap();
        let home = dir.path().join("home");
        let original = home.join("Videos").join("clip.mp4");
        add_item(&bin, "AAA.mp4", &original.display().to_string(), 1, b"video");
        let taken = home.join("notes.txt");
        fs::create_dir_all(&home).unwrap();
        fs::write(&taken, b"newer").unwrap();
        add_item(&bin, "BBB.txt", &taken.display().to_string(), 2, b"older");

        let items = read_bin_folder(&bin, "C:");
        let report = restore(&items, std::slice::from_ref(&bin));
        assert_eq!(report.done, 2);
        assert_eq!(fs::read(&original).unwrap(), b"video", "missing folder is recreated");
        assert_eq!(fs::read(&taken).unwrap(), b"newer");
        assert_eq!(report.renamed.len(), 1);
        assert_eq!(fs::read(home.join("notes (restored).txt")).unwrap(), b"older");
        assert!(read_bin_folder(&bin, "C:").is_empty());
    }

    #[test]
    fn delete_forever_removes_both_files() {
        let dir = tempfile::tempdir().unwrap();
        let bin = dir.path().join("bin");
        fs::create_dir_all(&bin).unwrap();
        add_item(&bin, "AAA.iso", "C:\\x.iso", 1, b"1234");
        let items = read_bin_folder(&bin, "C:");
        let report = delete_forever(&items, std::slice::from_ref(&bin));
        assert_eq!(report.done, 1);
        assert_eq!(report.bytes, 4);
        assert_eq!(fs::read_dir(&bin).unwrap().count(), 0);
    }

    #[test]
    fn items_outside_the_bin_are_refused() {
        let dir = tempfile::tempdir().unwrap();
        let bin = dir.path().join("bin");
        fs::create_dir_all(&bin).unwrap();
        let precious = dir.path().join("precious.txt");
        fs::write(&precious, b"keep").unwrap();
        let fake = RecycleItem {
            id: precious.display().to_string(),
            drive: "C:".into(),
            name: "precious.txt".into(),
            original_path: "C:\\x".into(),
            original_folder: "C:\\".into(),
            deleted_at: None,
            size: 4,
            is_folder: false,
            category: Category::Documents,
            data_path: precious.display().to_string(),
        };
        let report = delete_forever(std::slice::from_ref(&fake), std::slice::from_ref(&bin));
        assert_eq!(report.done, 0);
        assert!(precious.exists());
        assert_eq!(restore(&[fake], &[bin]).done, 0);
    }
}
