//! Live PC numbers for PC Stats and the status bar.

pub mod bottleneck;
pub mod gpu;

use crate::process::{self, ProcInfo};
use serde::Serialize;
use sysinfo::{Components, CpuRefreshKind, Disks, MemoryRefreshKind, RefreshKind, System};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Temp {
    pub label: String,
    pub celsius: f32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiskStat {
    pub mount: String,
    pub name: String,
    pub total: u64,
    pub free: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub at: i64,
    pub cpu_name: String,
    pub cpu: f32,
    pub cores: Vec<f32>,
    pub cpu_mhz: u64,
    pub cpu_temp: Option<f32>,
    pub temps: Vec<Temp>,
    pub ram_used: u64,
    pub ram_total: u64,
    pub swap_used: u64,
    pub swap_total: u64,
    pub uptime_secs: u64,
    pub gpu: Option<gpu::GpuLive>,
    pub disks: Vec<DiskStat>,
    pub top_cpu: Vec<ProcInfo>,
    pub top_memory: Vec<ProcInfo>,
    pub process_count: usize,
}

pub struct Monitor {
    system: System,
    components: Components,
    disks: Disks,
    gpu_tool: Option<String>,
}

impl Default for Monitor {
    fn default() -> Self {
        let mut system = System::new_with_specifics(
            RefreshKind::nothing().with_cpu(CpuRefreshKind::everything()).with_memory(MemoryRefreshKind::everything()),
        );
        system.refresh_cpu_all();
        let _ = process::list(&mut system);
        Monitor {
            system,
            components: Components::new_with_refreshed_list(),
            disks: Disks::new_with_refreshed_list(),
            gpu_tool: gpu::find_nvidia_smi(),
        }
    }
}

impl Monitor {
    /// Full snapshot (about 30-80 ms with processes). Call every 2 seconds at most.
    pub fn snapshot(&mut self, with_processes: bool) -> Snapshot {
        self.system.refresh_cpu_all();
        self.system.refresh_memory();
        self.components.refresh(false);
        self.disks.refresh(false);
        let cpus = self.system.cpus();
        let cpu_name = cpus.first().map(|c| c.brand().trim().to_string()).unwrap_or_default();
        let cpu_mhz = cpus.iter().map(|c| c.frequency()).max().unwrap_or(0);
        let cores: Vec<f32> = cpus.iter().map(|c| c.cpu_usage()).collect();
        let temps: Vec<Temp> = self
            .components
            .iter()
            .filter_map(|c| c.temperature().filter(|t| t.is_finite() && *t > 0.0).map(|t| Temp { label: c.label().to_string(), celsius: t }))
            .collect();
        let cpu_temp = temps
            .iter()
            .filter(|t| {
                let l = t.label.to_lowercase();
                l.contains("cpu") || l.contains("package") || l.contains("tctl") || l.contains("core") || l.contains("thermal zone")
            })
            .map(|t| t.celsius)
            .reduce(f32::max);
        let (top_cpu, top_memory, process_count) = if with_processes {
            let mut procs = process::list(&mut self.system);
            let count = procs.len();
            procs.retain(|p| p.name != "System Idle Process" && p.name != "Idle");
            procs.sort_by(|a, b| b.cpu.total_cmp(&a.cpu));
            let top_cpu = procs.iter().take(8).cloned().collect();
            procs.sort_by_key(|p| std::cmp::Reverse(p.memory));
            (top_cpu, procs.into_iter().take(8).collect(), count)
        } else {
            (Vec::new(), Vec::new(), 0)
        };
        Snapshot {
            at: crate::now_secs(),
            cpu_name,
            cpu: self.system.global_cpu_usage(),
            cores,
            cpu_mhz,
            cpu_temp,
            temps,
            ram_used: self.system.used_memory(),
            ram_total: self.system.total_memory(),
            swap_used: self.system.used_swap(),
            swap_total: self.system.total_swap(),
            uptime_secs: System::uptime(),
            gpu: self.gpu_tool.as_deref().and_then(gpu::read_nvidia),
            disks: self
                .disks
                .iter()
                .filter(|d| d.total_space() > 0)
                .map(|d| DiskStat {
                    mount: d.mount_point().to_string_lossy().to_string(),
                    name: d.name().to_string_lossy().to_string(),
                    total: d.total_space(),
                    free: d.available_space(),
                })
                .collect(),
            top_cpu,
            top_memory,
            process_count,
        }
    }
}
