//! The drives Space Finder can scan, with size, free space and type.

use serde::{Deserialize, Serialize};
use sysinfo::{DiskKind, Disks};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DriveInfo {
    /// `C:\` on Windows.
    pub root: String,
    pub label: String,
    pub total: u64,
    pub free: u64,
    /// "ssd", "hdd" or "unknown".
    pub kind: String,
    pub removable: bool,
    pub file_system: String,
}

impl DriveInfo {
    pub fn used(&self) -> u64 {
        self.total.saturating_sub(self.free)
    }

    /// Spinning drives slow down when read in many places at once.
    pub fn scan_threads(&self) -> usize {
        let cpus = std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(4);
        if self.kind == "hdd" {
            2
        } else {
            cpus.min(8)
        }
    }
}

pub fn list_drives() -> Vec<DriveInfo> {
    let disks = Disks::new_with_refreshed_list();
    let mut drives: Vec<DriveInfo> = disks
        .list()
        .iter()
        .filter(|disk| disk.total_space() > 0)
        .map(|disk| DriveInfo {
            root: disk.mount_point().display().to_string(),
            label: disk.name().to_string_lossy().into_owned(),
            total: disk.total_space(),
            free: disk.available_space(),
            kind: match disk.kind() {
                DiskKind::SSD => "ssd",
                DiskKind::HDD => "hdd",
                _ => "unknown",
            }
            .to_string(),
            removable: disk.is_removable(),
            file_system: disk.file_system().to_string_lossy().into_owned(),
        })
        .collect();
    drives.sort_by(|a, b| a.root.cmp(&b.root));
    drives.dedup_by(|a, b| a.root == b.root);
    drives
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_at_least_one_drive_with_sane_numbers() {
        let drives = list_drives();
        assert!(!drives.is_empty());
        for drive in drives {
            assert!(drive.free <= drive.total);
            assert!(drive.scan_threads() >= 1);
        }
    }

    #[test]
    fn hard_drives_get_fewer_threads() {
        let hdd = DriveInfo {
            root: "D:\\".into(),
            label: "Games".into(),
            total: 2,
            free: 1,
            kind: "hdd".into(),
            removable: false,
            file_system: "NTFS".into(),
        };
        assert_eq!(hdd.scan_threads(), 2);
        assert_eq!(hdd.used(), 1);
    }
}
