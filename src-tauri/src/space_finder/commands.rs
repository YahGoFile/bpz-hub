//! Commands the Space Finder screen calls (`sf_*`). Long jobs run on a
//! background thread and stream progress over a Channel, so the window
//! never freezes.

use super::SpaceFinderState;
use crate::admin_helper::{AdminRequest, FLAG};
use crate::paths::AppPaths;
use bpz_storage::drives::{list_drives, DriveInfo};
use bpz_storage::dupes::{check_removal, find_duplicates, DupeGroup, DupeOptions, DupeProgress};
use bpz_storage::history::{self, HistoryEntry};
use bpz_storage::recycle::{self, BinSummary, ItemReport, RecycleItem};
use bpz_storage::restore_bin::{Batch, RestoreBin, RestoreReport};
use bpz_storage::rules::{clean, find_all, CleanReport, CleanRequest, Finding, RuleSet, SystemEnv};
use bpz_storage::safety::Safety;
use bpz_storage::scan::{
    scan, CategoryStat, ExtensionStat, FileEntry, NodeView, ScanCounters, ScanOptions, ScanProgress,
    ScanStats,
};
use bpz_storage::snapshot::{diff, Growth, Snapshot, SnapshotStore};
use bpz_storage::trash_files::{send_to_recycle_bin, TrashReport};
use bpz_storage::util::now_secs;
use bpz_storage::StorageError;
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, SystemTime};
use tauri::ipc::Channel;
use tauri::State;
use tauri_plugin_opener::OpenerExt;

type CmdResult<T> = Result<T, StorageError>;

fn safety() -> Safety {
    Safety::for_windows(|name| std::env::var(name).ok())
}

/// "1 item", "3 items".
fn count(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

fn log(paths: &AppPaths, action: &str, summary: String, bytes: u64, batch_ids: Vec<String>) {
    let undoable = !batch_ids.is_empty() || action == "trash";
    let _ = history::append(
        &paths.history,
        &HistoryEntry {
            at: now_secs(),
            action: action.into(),
            summary,
            bytes,
            batch_ids,
            undoable,
        },
    );
}

async fn blocking<T: Send + 'static>(
    job: impl FnOnce() -> CmdResult<T> + Send + 'static,
) -> CmdResult<T> {
    tauri::async_runtime::spawn_blocking(job)
        .await
        .map_err(|e| StorageError::Refused(format!("Background job failed: {e}")))?
}

// ---------------------------------------------------------------------------

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    pub elevated: bool,
    pub never_touched: Vec<String>,
}

#[tauri::command]
pub fn sf_status() -> Status {
    Status {
        elevated: bpz_storage::win::is_elevated(),
        never_touched: safety().protected_paths(),
    }
}

#[tauri::command(async)]
pub fn sf_drives() -> Vec<DriveInfo> {
    list_drives()
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanOverview {
    pub root: NodeView,
    pub top_files: Vec<FileEntry>,
    pub old_files: Vec<FileEntry>,
    pub categories: Vec<CategoryStat>,
    pub extensions: Vec<ExtensionStat>,
    pub stats: ScanStats,
    pub growth: Option<Growth>,
    pub finished_at: i64,
}

#[tauri::command]
pub async fn sf_scan(
    root: String,
    threads: Option<usize>,
    on_progress: Channel<ScanProgress>,
    state: State<'_, SpaceFinderState>,
    paths: State<'_, AppPaths>,
) -> CmdResult<ScanOverview> {
    state.scan_cancel.store(false, Ordering::Relaxed);
    let cancel = state.scan_cancel.clone();
    let snapshots = paths.snapshots.clone();

    let result = blocking(move || {
        let counters = Arc::new(ScanCounters::default());
        let done = Arc::new(AtomicBool::new(false));
        let ticker = {
            let counters = counters.clone();
            let done = done.clone();
            std::thread::spawn(move || {
                while !done.load(Ordering::Relaxed) {
                    let _ = on_progress.send(counters.snapshot());
                    std::thread::sleep(Duration::from_millis(150));
                }
                let _ = on_progress.send(counters.snapshot());
            })
        };
        let mut options = ScanOptions::new(&root);
        if let Some(threads) = threads {
            options.threads = threads.clamp(1, 16);
        }
        let result = scan(&options, &cancel, &counters);
        done.store(true, Ordering::Relaxed);
        let _ = ticker.join();
        result
    })
    .await?;

    // Compare with the last scan of the same drive, then save this one.
    let snapshot = Snapshot::from_scan(&result, 4, 256 * 1024 * 1024);
    let growth = SnapshotStore::open(&snapshots).ok().and_then(|store| {
        let previous = store.latest_before(&snapshot.root_path, snapshot.taken_at);
        let _ = store.save(&snapshot);
        previous.map(|old| diff(&old, &snapshot, 512 * 1024 * 1024))
    });

    let overview = ScanOverview {
        root: result
            .view(&[])
            .ok_or_else(|| StorageError::NotFound("the scanned drive".into()))?,
        top_files: result.top_files.clone(),
        old_files: result.old_files.clone(),
        categories: result.categories.clone(),
        extensions: result.extensions.clone(),
        stats: result.stats.clone(),
        growth,
        finished_at: result.finished_at,
    };
    if let Ok(mut last) = state.last_scan.lock() {
        *last = Some(Arc::new(result));
    }
    Ok(overview)
}

#[tauri::command]
pub fn sf_cancel_scan(state: State<'_, SpaceFinderState>) {
    state.scan_cancel.store(true, Ordering::Relaxed);
}

fn with_scan<T>(
    state: &SpaceFinderState,
    f: impl FnOnce(&bpz_storage::scan::ScanResult) -> Option<T>,
) -> CmdResult<T> {
    let last = state
        .last_scan
        .lock()
        .map_err(|_| StorageError::Refused("Scan data is busy, try again.".into()))?;
    let scan = last
        .as_ref()
        .ok_or_else(|| StorageError::NotFound("a scan (run one first)".into()))?;
    f(scan).ok_or_else(|| StorageError::NotFound("that folder in the last scan".into()))
}

#[tauri::command]
pub fn sf_folder(index_path: Vec<u32>, state: State<'_, SpaceFinderState>) -> CmdResult<NodeView> {
    with_scan(&state, |scan| scan.view(&index_path))
}

#[tauri::command]
pub fn sf_locate(path: String, state: State<'_, SpaceFinderState>) -> CmdResult<Vec<u32>> {
    with_scan(&state, |scan| Some(scan.locate(&path)))
}

// ---------------------------------------------------------------------------
// Quick wins

#[tauri::command]
pub async fn sf_quick_wins() -> CmdResult<Vec<Finding>> {
    blocking(|| {
        let rules = RuleSet::builtin()?;
        Ok(find_all(&rules, &SystemEnv::detect(), SystemTime::now()))
    })
    .await
}

#[derive(Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct CleanOutcome {
    pub report: CleanReport,
    /// Filled when admin clean-ups ran in the admin helper.
    pub admin_report: Option<CleanReport>,
    pub admin_error: Option<String>,
}

fn run_admin_clean(rule_ids: Vec<String>, paths: &AppPaths) -> Result<CleanReport, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let stamp = now_secs();
    let request_path = paths.data.join(format!("admin-request-{stamp}.json"));
    let report_path = paths.data.join(format!("admin-report-{stamp}.json"));
    let request = AdminRequest {
        rule_ids,
        restore_bin: paths.restore_bin.clone(),
        label: "Quick wins (admin)".into(),
    };
    std::fs::write(
        &request_path,
        serde_json::to_string(&request).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    let args = format!(
        "{FLAG} \"{}\" \"{}\"",
        request_path.display(),
        report_path.display()
    );
    let outcome = bpz_storage::win::run_elevated_and_wait(&exe.display().to_string(), &args);
    let _ = std::fs::remove_file(&request_path);
    outcome.map_err(|e| e.to_string())?;
    let text = std::fs::read_to_string(&report_path)
        .map_err(|_| "The admin helper didn't report back.".to_string())?;
    let _ = std::fs::remove_file(&report_path);
    serde_json::from_str(&text).map_err(|_| text)
}

#[tauri::command]
pub async fn sf_clean(
    rule_ids: Vec<String>,
    include_admin: bool,
    paths: State<'_, AppPaths>,
) -> CmdResult<CleanOutcome> {
    let paths = paths.inner().clone();
    blocking(move || {
        let rules = RuleSet::builtin()?;
        let env = SystemEnv::detect();
        let safety = safety();
        let elevated = bpz_storage::win::is_elevated();
        let report = clean(&CleanRequest {
            rules: &rules,
            rule_ids: &rule_ids,
            env: &env,
            safety: &safety,
            default_bin: &paths.restore_bin,
            elevated,
            now: SystemTime::now(),
            label: "Quick wins",
        })?;

        let mut outcome = CleanOutcome {
            report,
            ..CleanOutcome::default()
        };
        if include_admin && !outcome.report.needs_admin.is_empty() {
            let admin_ids: Vec<String> = rule_ids
                .iter()
                .filter(|id| rules.get(id).is_some_and(|r| r.admin))
                .cloned()
                .collect();
            match run_admin_clean(admin_ids, &paths) {
                Ok(admin) => outcome.admin_report = Some(admin),
                Err(error) => outcome.admin_error = Some(error),
            }
        }

        let mut bytes = outcome.report.cleaned_bytes;
        let mut batches: Vec<String> = outcome.report.batches.iter().map(|b| b.id.clone()).collect();
        if let Some(admin) = &outcome.admin_report {
            bytes += admin.cleaned_bytes;
            batches.extend(admin.batches.iter().map(|b| b.id.clone()));
        }
        if bytes > 0 {
            log(&paths, "clean", format!("Quick wins: {}", count(rule_ids.len(), "clean-up", "clean-ups")), bytes, batches);
        }
        Ok(outcome)
    })
    .await
}

#[tauri::command]
pub async fn sf_restore_batches(
    ids: Vec<String>,
    paths: State<'_, AppPaths>,
) -> CmdResult<RestoreReport> {
    let paths = paths.inner().clone();
    blocking(move || {
        let mut total = RestoreReport::default();
        for id in &ids {
            let mut found = false;
            for root in paths.all_restore_bins() {
                let Ok(bin) = RestoreBin::open(&root) else { continue };
                if let Ok(report) = bin.restore(id) {
                    found = true;
                    total.restored += report.restored;
                    total.restored_bytes += report.restored_bytes;
                    total.renamed.extend(report.renamed);
                    total.failed.extend(report.failed);
                    break;
                }
            }
            if !found {
                total.failed.push(format!(
                    "Clean-up {id} is past its 24 hours and can't be undone any more."
                ));
            }
        }
        if total.restored > 0 {
            log(&paths, "restore", format!("Undid {}", count(ids.len(), "clean-up", "clean-ups")), total.restored_bytes, vec![]);
        }
        Ok(total)
    })
    .await
}

#[tauri::command]
pub fn sf_restore_bin_list(paths: State<'_, AppPaths>) -> Vec<Batch> {
    let mut batches: Vec<Batch> = paths
        .all_restore_bins()
        .iter()
        .filter_map(|root| RestoreBin::open(root).ok())
        .flat_map(|bin| bin.list())
        .collect();
    batches.sort_by_key(|b| std::cmp::Reverse(b.created));
    batches
}

// ---------------------------------------------------------------------------
// Recycle Bin

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DriveBinTotals {
    pub drive: String,
    pub bytes: u64,
    pub items: u64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RecycleOverview {
    pub items: Vec<RecycleItem>,
    pub summary: BinSummary,
    pub drives: Vec<DriveBinTotals>,
}

fn bin_folders() -> Vec<PathBuf> {
    recycle::user_bin_folders().into_iter().map(|(_, folder)| folder).collect()
}

fn items_by_id(ids: &[String]) -> Vec<RecycleItem> {
    recycle::list_all()
        .into_iter()
        .filter(|item| ids.contains(&item.id))
        .collect()
}

#[tauri::command]
pub async fn sf_recycle_list() -> CmdResult<RecycleOverview> {
    blocking(|| {
        let items = recycle::list_all();
        let summary = recycle::summarize(&items, now_secs());
        let drives = recycle::user_bin_folders()
            .into_iter()
            .filter_map(|(drive, _)| {
                let (bytes, items) = bpz_storage::win::query_recycle_bin(&drive)?;
                Some(DriveBinTotals { drive, bytes, items })
            })
            .collect();
        Ok(RecycleOverview { items, summary, drives })
    })
    .await
}

fn notify_bins() {
    for folder in bin_folders() {
        bpz_storage::win::notify_folder_changed(&folder.display().to_string());
    }
}

#[tauri::command]
pub async fn sf_recycle_restore(ids: Vec<String>, paths: State<'_, AppPaths>) -> CmdResult<ItemReport> {
    let paths = paths.inner().clone();
    blocking(move || {
        let report = recycle::restore(&items_by_id(&ids), &bin_folders());
        notify_bins();
        if report.done > 0 {
            log(&paths, "recycle-restore", format!("Restored {} from the Recycle Bin", count(report.done as usize, "item", "items")), report.bytes, vec![]);
        }
        Ok(report)
    })
    .await
}

#[tauri::command]
pub async fn sf_recycle_delete(ids: Vec<String>, paths: State<'_, AppPaths>) -> CmdResult<ItemReport> {
    let paths = paths.inner().clone();
    blocking(move || {
        let report = recycle::delete_forever(&items_by_id(&ids), &bin_folders());
        notify_bins();
        if report.done > 0 {
            log(&paths, "recycle-delete", format!("Deleted {} from the Recycle Bin for good", count(report.done as usize, "item", "items")), report.bytes, vec![]);
        }
        Ok(report)
    })
    .await
}

#[tauri::command]
pub async fn sf_recycle_empty(paths: State<'_, AppPaths>) -> CmdResult<u64> {
    let paths = paths.inner().clone();
    blocking(move || {
        let before: u64 = recycle::summarize(&recycle::list_all(), now_secs()).bytes;
        recycle::empty_all()?;
        log(&paths, "recycle-empty", "Emptied the Recycle Bin".into(), before, vec![]);
        Ok(before)
    })
    .await
}

// ---------------------------------------------------------------------------
// Duplicates

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct DupeProgressView {
    pub phase: u64,
    pub done: u64,
    pub total: u64,
}

fn default_dupe_roots() -> Vec<PathBuf> {
    let Ok(profile) = std::env::var("USERPROFILE") else {
        return Vec::new();
    };
    ["Desktop", "Documents", "Downloads", "Pictures", "Videos", "Music"]
        .iter()
        .map(|sub| Path::new(&profile).join(sub))
        .filter(|p| p.is_dir())
        .collect()
}

#[tauri::command]
pub async fn sf_find_duplicates(
    roots: Option<Vec<String>>,
    min_size: Option<u64>,
    on_progress: Channel<DupeProgressView>,
    state: State<'_, SpaceFinderState>,
) -> CmdResult<Vec<DupeGroup>> {
    state.dupe_cancel.store(false, Ordering::Relaxed);
    let cancel = state.dupe_cancel.clone();
    let roots: Vec<PathBuf> = match roots {
        Some(list) if !list.is_empty() => list.into_iter().map(PathBuf::from).collect(),
        _ => default_dupe_roots(),
    };
    let groups = blocking(move || {
        let progress = Arc::new(DupeProgress::default());
        let done = Arc::new(AtomicBool::new(false));
        let ticker = {
            let progress = progress.clone();
            let done = done.clone();
            std::thread::spawn(move || {
                while !done.load(Ordering::Relaxed) {
                    let _ = on_progress.send(DupeProgressView {
                        phase: progress.phase.load(Ordering::Relaxed),
                        done: progress.done.load(Ordering::Relaxed),
                        total: progress.total.load(Ordering::Relaxed),
                    });
                    std::thread::sleep(Duration::from_millis(200));
                }
            })
        };
        let options = DupeOptions {
            roots,
            min_size: min_size.unwrap_or(1024 * 1024),
        };
        let result = find_duplicates(&options, &cancel, &progress);
        done.store(true, Ordering::Relaxed);
        let _ = ticker.join();
        result
    })
    .await?;
    if let Ok(mut last) = state.last_dupes.lock() {
        *last = groups.clone();
    }
    Ok(groups)
}

#[tauri::command]
pub fn sf_cancel_duplicates(state: State<'_, SpaceFinderState>) {
    state.dupe_cancel.store(true, Ordering::Relaxed);
}

#[tauri::command]
pub async fn sf_trash(paths_to_trash: Vec<String>, paths: State<'_, AppPaths>) -> CmdResult<TrashReport> {
    let paths = paths.inner().clone();
    blocking(move || {
        let report = send_to_recycle_bin(&paths_to_trash, &safety());
        if !report.moved.is_empty() {
            log(&paths, "trash", format!("Sent {} to the Recycle Bin", count(report.moved.len(), "item", "items")), report.bytes, vec![]);
        }
        Ok(report)
    })
    .await
}

#[tauri::command]
pub async fn sf_trash_duplicates(
    hash: String,
    remove: Vec<String>,
    state: State<'_, SpaceFinderState>,
    paths: State<'_, AppPaths>,
) -> CmdResult<TrashReport> {
    let group = state
        .last_dupes
        .lock()
        .ok()
        .and_then(|groups| groups.iter().find(|g| g.hash == hash).cloned())
        .ok_or_else(|| StorageError::NotFound("that duplicate group (search again)".into()))?;
    check_removal(&group, &remove).map_err(StorageError::Refused)?;
    let paths = paths.inner().clone();
    blocking(move || {
        let report = send_to_recycle_bin(&remove, &safety());
        if !report.moved.is_empty() {
            log(&paths, "trash", format!("Removed {}", count(report.moved.len(), "duplicate copy", "duplicate copies")), report.bytes, vec![]);
        }
        Ok(report)
    })
    .await
}

// ---------------------------------------------------------------------------

#[tauri::command(async)]
pub fn sf_reveal(path: String, app: tauri::AppHandle) -> CmdResult<()> {
    app.opener()
        .reveal_item_in_dir(&path)
        .map_err(|e| StorageError::Refused(format!("Couldn't open Explorer: {e}")))
}

#[tauri::command]
pub fn sf_history(limit: Option<usize>, paths: State<'_, AppPaths>) -> Vec<HistoryEntry> {
    history::read(&paths.history, limit.unwrap_or(50))
}

/// Windows.old and other system clean-ups belong to Windows' own tool.
#[tauri::command(async)]
pub fn sf_open_disk_cleanup() -> CmdResult<()> {
    if !cfg!(windows) {
        return Err(StorageError::Unsupported("Disk Cleanup"));
    }
    std::process::Command::new("cleanmgr.exe")
        .spawn()
        .map(|_| ())
        .map_err(|e| StorageError::Refused(format!("Couldn't open Disk Cleanup: {e}")))
}

/// Weekly auto clean: safe, non-admin Quick wins only, into the restore bin
/// (so Undo history can put it back). Returns bytes freed.
pub fn auto_clean(paths: &AppPaths) -> Result<u64, bpz_storage::error::StorageError> {
    let rules = RuleSet::builtin()?;
    let env = SystemEnv::detect();
    let safety = safety();
    // FiveM's server cache is left alone: clearing it weekly would mean long loading screens.
    let ids: Vec<String> = rules
        .rules
        .iter()
        .filter(|r| r.safety == bpz_storage::rules::SafetyLevel::Safe && !r.admin && r.id != "fivem-cache")
        .map(|r| r.id.clone())
        .collect();
    let report = clean(&CleanRequest {
        rules: &rules,
        rule_ids: &ids,
        env: &env,
        safety: &safety,
        default_bin: &paths.restore_bin,
        elevated: false,
        now: SystemTime::now(),
        label: "Weekly auto clean",
    })?;
    let batches = report.batches.iter().map(|b| b.id.clone()).collect();
    log(paths, "clean", "Weekly auto clean".into(), report.cleaned_bytes, batches);
    Ok(report.cleaned_bytes)
}
