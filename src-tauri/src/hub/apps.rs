//! Apps: the universal installer (winget).
use super::{blocking, HubResult, HubState};
use bpz_core::apps::catalog::{self, Bundle, CatalogApp};
use bpz_core::apps::winget::{self, Package};
use bpz_core::{process, HubError};
use serde::Serialize;
use std::path::PathBuf;
use std::sync::atomic::Ordering;
use tauri::ipc::Channel;
use tauri::AppHandle;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Catalog {
    pub winget: Option<String>,
    pub apps: Vec<CatalogApp>,
    pub bundles: Vec<Bundle>,
}

#[tauri::command]
pub async fn apps_catalog() -> HubResult<Catalog> {
    blocking(|| Ok(Catalog { winget: winget::version(), apps: catalog::APPS.to_vec(), bundles: catalog::BUNDLES.to_vec() })).await
}

#[tauri::command]
pub async fn apps_search(query: String) -> HubResult<Vec<Package>> {
    if query.trim().len() < 2 {
        return Ok(Vec::new());
    }
    blocking(move || winget::search(&query)).await
}

fn installed(state: &HubState, fresh: bool) -> HubResult<Vec<Package>> {
    let now = bpz_core::now_secs();
    if !fresh {
        if let Some((at, list)) = state.installed_cache.lock().ok().and_then(|c| c.clone()) {
            if now - at < 60 {
                return Ok(list);
            }
        }
    }
    let list = winget::installed()?;
    if let Ok(mut c) = state.installed_cache.lock() {
        *c = Some((now, list.clone()));
    }
    Ok(list)
}

#[tauri::command]
pub async fn apps_installed(fresh: bool, app: AppHandle) -> HubResult<Vec<Package>> {
    blocking(move || installed(&super::state(&app), fresh)).await
}

#[tauri::command]
pub async fn apps_updates() -> HubResult<Vec<Package>> {
    blocking(winget::upgrades).await
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Progress {
    /// 0-100, or -1 for a status line.
    pub percent: f32,
    pub line: String,
}

/// install / upgrade / uninstall one app. One at a time.
#[tauri::command]
pub async fn apps_run(action: String, id: String, on_progress: Channel<Progress>, app: AppHandle) -> HubResult<String> {
    blocking(move || {
        let state = super::state(&app);
        if state.installing.swap(true, Ordering::SeqCst) {
            return Err(HubError::msg("Another app is installing. It'll be your turn in a moment."));
        }
        let result = winget::run(&action, &id, &|percent, line| {
            let _ = on_progress.send(Progress { percent, line: line.to_string() });
        });
        state.installing.store(false, Ordering::SeqCst);
        if let Ok(mut c) = state.installed_cache.lock() {
            *c = None;
        }
        result
    })
    .await
}

/// Runs an installer file Ray picked (.exe / .msi), the same as double-clicking it.
#[tauri::command(async)]
pub fn apps_install_file(path: PathBuf) -> HubResult<()> {
    let lower = path.to_string_lossy().to_ascii_lowercase();
    if !(lower.ends_with(".exe") || lower.ends_with(".msi") || lower.ends_with(".msix") || lower.ends_with(".appx")) || !path.is_file() {
        return Err(HubError::msg("Pick an installer (.exe, .msi or .msix)."));
    }
    process::open(&path.to_string_lossy())
}
