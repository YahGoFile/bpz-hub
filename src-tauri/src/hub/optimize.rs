use super::{blocking, HubResult};
use bpz_core::optimize::power::{self, PowerPlan};
use bpz_core::optimize::startup::{self, StartupApp};
use bpz_core::HubError;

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
