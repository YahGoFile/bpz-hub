use super::{blocking, HubResult, HubState};
use bpz_core::stats::bottleneck::{self, Sample, Verdict};
use bpz_core::stats::gpu::{self, GpuInfo};
use bpz_core::stats::Snapshot;
use bpz_core::{process, HubError};
use serde::Serialize;
use tauri::{AppHandle, State};

pub fn sample_of(s: &Snapshot) -> Sample {
    Sample {
        cpu: s.cpu,
        max_core: s.cores.iter().copied().fold(0.0, f32::max),
        gpu: s.gpu.as_ref().map(|g| g.usage),
        vram_used: s.gpu.as_ref().map(|g| g.vram_used),
        vram_total: s.gpu.as_ref().map(|g| g.vram_total),
        gpu_temp: s.gpu.as_ref().and_then(|g| g.temp),
        cpu_temp: s.cpu_temp,
        ram_used: s.ram_used,
        ram_total: s.ram_total,
    }
}

#[tauri::command]
pub async fn stats_snapshot(app: AppHandle) -> HubResult<Snapshot> {
    blocking(move || {
        let state = super::state(&app);
        let mut monitor = state.monitor.lock().map_err(|_| HubError::msg("Busy"))?;
        Ok(monitor.snapshot(true))
    })
    .await
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Point {
    pub at: i64,
    pub cpu: f32,
    pub gpu: Option<f32>,
    pub cpu_temp: Option<f32>,
    pub gpu_temp: Option<f32>,
    pub ram: f32,
}

/// The last 10 minutes (one point every 2 s), for the graphs.
#[tauri::command]
pub fn stats_history(state: State<'_, HubState>) -> Vec<Point> {
    state
        .samples
        .lock()
        .map(|s| {
            s.iter()
                .map(|(at, x)| Point { at: *at, cpu: x.cpu, gpu: x.gpu, cpu_temp: x.cpu_temp, gpu_temp: x.gpu_temp, ram: x.ram_used as f32 / x.ram_total.max(1) as f32 * 100.0 })
                .collect()
        })
        .unwrap_or_default()
}

/// Uses the last 2 minutes.
#[tauri::command]
pub fn stats_bottleneck(state: State<'_, HubState>) -> Vec<Verdict> {
    let samples: Vec<Sample> = state.samples.lock().map(|s| s.iter().rev().take(60).map(|(_, x)| *x).collect()).unwrap_or_default();
    bottleneck::analyse(&samples)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Card {
    pub info: GpuInfo,
    pub friendly_version: Option<String>,
    pub advice: Option<String>,
}

#[tauri::command]
pub async fn stats_gpu_cards() -> HubResult<Vec<Card>> {
    blocking(|| {
        let now = bpz_core::now_secs();
        Ok(gpu::read_cards()
            .into_iter()
            .map(|info| Card {
                friendly_version: info.name.contains("NVIDIA").then(|| gpu::nvidia_friendly_version(&info.driver_version)).flatten(),
                advice: gpu::driver_advice(info.driver_date, now),
                info,
            })
            .collect())
    })
    .await
}

/// Closes a program politely (force only when asked). Windows parts are refused.
#[tauri::command(async)]
pub fn stats_end_process(pid: u32, name: String, force: bool) -> HubResult<()> {
    if process::is_protected(&name) {
        return Err(HubError::msg(format!("{name} is part of Windows, so Wain Hub won't close it.")));
    }
    process::close(&pid.to_string(), force)
}
