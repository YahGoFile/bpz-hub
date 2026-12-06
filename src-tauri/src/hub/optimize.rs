use super::{blocking, HubResult};
use bpz_core::optimize::power::{self, PowerPlan};
use bpz_core::optimize::startup::{self, StartupApp};
use bpz_core::optimize::tweaks::{self, TweakState, UndoStore};
use bpz_core::{json_store, HubError};
use tauri::AppHandle;

#[tauri::command]
pub async fn opt_startup_list() -> HubResult<Vec<StartupApp>> {
    blocking(|| Ok(startup::list())).await
}

/// Same switch Task Manager uses. "All users" apps ask Windows for admin once.
#[tauri::command]
pub async fn opt_startup_set(id: String, enabled: bool) -> HubResult<()> {
    blocking(move || match startup::set_enabled(&id, enabled) {
        Ok(()) => Ok(()),
        Err(e) if id.starts_with("HKLM|") => crate::admin_helper::run_startup_elevated(&id, enabled).map_err(|_| e),
        Err(e) => Err(e),
    })
    .await
}

#[tauri::command]
pub async fn opt_power_plans() -> HubResult<Vec<PowerPlan>> {
    blocking(power::list).await
}

#[tauri::command]
pub async fn opt_power_set(guid: String) -> HubResult<()> {
    if !guid.chars().all(|c| c.is_ascii_hexdigit() || c == '-') {
        return Err(HubError::msg("Unknown power plan."));
    }
    blocking(move || power::set_active(&guid)).await
}

#[tauri::command]
pub async fn opt_power_add_ultimate() -> HubResult<Vec<PowerPlan>> {
    blocking(|| {
        power::add_ultimate()?;
        power::list()
    })
    .await
}

#[tauri::command]
pub async fn opt_tweaks(app: AppHandle) -> HubResult<Vec<TweakState>> {
    blocking(move || {
        let state = super::state(&app);
        Ok(tweaks::states(&json_store::load(&state.file("tweaks-undo.json"))))
    })
    .await
}

/// on = true: record the old values, then switch on. on = false: put the old values back.
#[tauri::command]
pub async fn opt_tweak_set(id: String, on: bool, app: AppHandle) -> HubResult<()> {
    blocking(move || {
        let state = super::state(&app);
        let tweak = tweaks::find(&id).ok_or_else(|| HubError::msg("Unknown tweak."))?;
        let path = state.file("tweaks-undo.json");
        let mut undo: UndoStore = json_store::load(&path);
        let values = if on {
            let (on_values, before) = tweaks::plan_on(tweak);
            undo.tweaks.entry(id.clone()).or_insert(before);
            on_values
        } else {
            // No record means Windows' default was there: use the "opposite" by deleting our values.
            undo.tweaks.get(&id).cloned().unwrap_or_else(|| tweak.values.iter().map(|v| (v.key.to_string(), v.name.to_string(), v.kind.to_string(), None)).collect())
        };
        if tweak.admin {
            crate::admin_helper::run_tweak_elevated(&id, &values)?;
        } else {
            tweaks::write(tweak, &values)?;
        }
        if id == "mouse-accel-off" {
            tweaks::apply_mouse_now();
        }
        if !on {
            undo.tweaks.remove(&id);
        }
        json_store::save(&path, &undo)
    })
    .await
}
