//! Live numbers for the status bar. Only what's real today: CPU and memory.
//! (GPU, temps, ping and volume arrive with PC Stats, Network and Audio.)

use serde::Serialize;
use std::sync::Mutex;
use sysinfo::{CpuRefreshKind, MemoryRefreshKind, RefreshKind, System};

pub struct SystemState(Mutex<System>);

impl Default for SystemState {
    fn default() -> Self {
        let mut system = System::new_with_specifics(
            RefreshKind::nothing()
                .with_cpu(CpuRefreshKind::nothing().with_cpu_usage())
                .with_memory(MemoryRefreshKind::nothing().with_ram()),
        );
        // CPU usage needs two readings; take the first now.
        system.refresh_cpu_usage();
        SystemState(Mutex::new(system))
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemSnapshot {
    pub cpu: f32,
    pub ram_used: u64,
    pub ram_total: u64,
}

/// Cheap: refreshes only CPU usage and RAM (called every 2 seconds).
#[tauri::command]
pub fn sys_snapshot(state: tauri::State<'_, SystemState>) -> SystemSnapshot {
    let Ok(mut system) = state.0.lock() else {
        return SystemSnapshot { cpu: 0.0, ram_used: 0, ram_total: 0 };
    };
    system.refresh_cpu_usage();
    system.refresh_memory_specifics(MemoryRefreshKind::nothing().with_ram());
    SystemSnapshot {
        cpu: system.global_cpu_usage(),
        ram_used: system.used_memory(),
        ram_total: system.total_memory(),
    }
}
