use super::{blocking, HubResult};
use bpz_core::audio::{self, mic, smart_mix, Device};
use bpz_core::process;
use serde::Serialize;
use std::path::Path;

#[tauri::command]
pub async fn audio_devices() -> HubResult<Vec<Device>> {
    blocking(audio::devices).await
}

#[tauri::command]
pub async fn audio_set_device_volume(id: String, volume: f32) -> HubResult<()> {
    blocking(move || audio::set_device_volume(&id, volume)).await
}

#[tauri::command]
pub async fn audio_set_device_mute(id: String, muted: bool) -> HubResult<()> {
    blocking(move || audio::set_device_mute(&id, muted)).await
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppAudio {
    pub pid: u32,
    pub name: String,
    pub volume: f32,
    pub muted: bool,
    pub peak: f32,
    /// Smart Mix group name, if any.
    pub group: Option<String>,
}

#[tauri::command]
pub async fn audio_apps(app: tauri::AppHandle) -> HubResult<Vec<AppAudio>> {
    blocking(move || {
        let state = super::state(&app);
        let config = state.settings().smart_mix;
        let sessions = audio::sessions()?;
        let names = {
            let mut cache = state.proc_names.lock().map_err(|_| bpz_core::HubError::msg("Busy"))?;
            let now = bpz_core::now_secs();
            let missing = sessions.iter().any(|s| !cache.1.contains_key(&s.pid));
            if now - cache.0 >= 5 || missing {
                cache.1 = process::list(&mut sysinfo::System::new()).into_iter().map(|p| (p.pid, p.name)).collect();
                cache.0 = now;
            }
            cache.1.clone()
        };
        Ok(sessions
            .into_iter()
            .map(|s| {
                let name = names.get(&s.pid).cloned().unwrap_or_else(|| format!("App {}", s.pid));
                let group = smart_mix::group_of(&config, &name).and_then(|g| config.groups.get(g)).map(|g| g.name.clone());
                AppAudio { pid: s.pid, name, volume: s.volume, muted: s.muted, peak: s.peak, group }
            })
            .collect())
    })
    .await
}

#[tauri::command]
pub async fn audio_set_app_volume(pid: u32, volume: f32) -> HubResult<()> {
    blocking(move || audio::set_app_volume(pid, volume)).await
}

#[tauri::command]
pub async fn audio_set_app_mute(pid: u32, muted: bool) -> HubResult<()> {
    blocking(move || audio::set_app_mute(pid, muted)).await
}

#[tauri::command]
pub async fn audio_mic_status() -> HubResult<mic::MicSetup> {
    blocking(|| {
        let devices = audio::devices().unwrap_or_default();
        let names: Vec<String> = devices.iter().map(|d| d.name.clone()).collect();
        let default_mic = devices.iter().find(|d| d.kind == "input" && d.is_default).map(|d| d.name.clone());
        Ok(mic::status(Path::new(mic::APO_DIR), &names, default_mic.as_deref()))
    })
    .await
}

/// Writes the preset into Equalizer APO's folder (Program Files = admin once).
#[tauri::command]
pub async fn audio_mic_apply(mic_name: String, remove: bool) -> HubResult<()> {
    blocking(move || crate::admin_helper::run_apo_elevated(&mic_name, remove)).await
}

#[tauri::command(async)]
pub fn audio_open(target: String) -> HubResult<()> {
    let allowed = match target.as_str() {
        "sound-settings" => "ms-settings:sound",
        "apo-download" => "https://sourceforge.net/projects/equalizerapo/",
        "vbcable-download" => "https://vb-audio.com/Cable/",
        "apo-configurator" => "C:\\Program Files\\EqualizerAPO\\Configurator.exe",
        "app-installer" => "ms-windows-store://pdp/?productid=9NBLGGH4NNS1",
        "nvidia-app" => "https://www.nvidia.com/en-au/software/nvidia-app/",
        _ => return Err(bpz_core::HubError::msg("Unknown link.")),
    };
    process::open(allowed)
}
