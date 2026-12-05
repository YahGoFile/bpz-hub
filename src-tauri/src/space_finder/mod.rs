//! Space Finder: see what's using your drives and clean it up safely.
//! The engine is `bpz-storage`; this folder only connects it to the app.

pub mod commands;

use crate::paths::AppPaths;
use bpz_storage::dupes::DupeGroup;
use bpz_storage::restore_bin::{RestoreBin, DEFAULT_KEEP_SECS};
use bpz_storage::scan::ScanResult;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

#[derive(Default)]
pub struct SpaceFinderState {
    pub scan_cancel: Arc<AtomicBool>,
    pub last_scan: Mutex<Option<Arc<ScanResult>>>,
    pub dupe_cancel: Arc<AtomicBool>,
    pub last_dupes: Mutex<Vec<DupeGroup>>,
}

/// Clean-ups stay restorable for 24 hours; after that they're deleted.
pub fn purge_old_restore_bins(paths: &AppPaths) {
    let bins = paths.all_restore_bins();
    std::thread::spawn(move || {
        let now = bpz_storage::util::now_secs();
        for root in bins {
            if let Ok(bin) = RestoreBin::open(&root) {
                bin.purge_older_than(now, DEFAULT_KEEP_SECS);
            }
        }
    });
}
