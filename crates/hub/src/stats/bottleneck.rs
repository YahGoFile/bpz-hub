//! Bottleneck detector: what's holding FPS back, in plain English, with the
//! one thing to change. Works from a short run of live samples.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Sample {
    pub cpu: f32,
    /// Busiest single core.
    pub max_core: f32,
    pub gpu: Option<f32>,
    pub vram_used: Option<u64>,
    pub vram_total: Option<u64>,
    pub gpu_temp: Option<f32>,
    pub cpu_temp: Option<f32>,
    pub ram_used: u64,
    pub ram_total: u64,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Verdict {
    /// "gpu", "cpu-thread", "cpu", "vram", "ram", "heat-gpu", "heat-cpu", "none", "idle"
    pub kind: String,
    pub title: String,
    pub detail: String,
    pub fix: String,
}

fn avg(values: impl Iterator<Item = f32>) -> Option<f32> {
    let (sum, n) = values.fold((0.0, 0u32), |(s, n), v| (s + v, n + 1));
    (n > 0).then(|| sum / n as f32)
}

fn v(kind: &str, title: &str, detail: String, fix: &str) -> Verdict {
    Verdict { kind: kind.into(), title: title.into(), detail, fix: fix.into() }
}

/// Most serious first. Needs about 10+ samples taken while the game runs.
pub fn analyse(samples: &[Sample]) -> Vec<Verdict> {
    if samples.len() < 5 {
        return vec![v("idle", "Not enough data yet", "Play for a minute with PC Stats open.".into(), "Keep it running while you play.")];
    }
    let mut out = Vec::new();
    let gpu = avg(samples.iter().filter_map(|s| s.gpu));
    let cpu = avg(samples.iter().map(|s| s.cpu)).unwrap_or(0.0);
    let max_core = avg(samples.iter().map(|s| s.max_core)).unwrap_or(0.0);
    let gpu_temp = samples.iter().filter_map(|s| s.gpu_temp).reduce(f32::max);
    let cpu_temp = samples.iter().filter_map(|s| s.cpu_temp).reduce(f32::max);
    let vram = samples
        .iter()
        .filter_map(|s| Some(s.vram_used? as f64 / s.vram_total.filter(|t| *t > 0)? as f64))
        .reduce(f64::max);
    let ram = samples.iter().map(|s| s.ram_used as f64 / s.ram_total.max(1) as f64).reduce(f64::max).unwrap_or(0.0);

    if let Some(t) = gpu_temp.filter(|t| *t >= 85.0) {
        out.push(v("heat-gpu", "Graphics card is running hot", format!("Peaked at {t:.0} °C. Above about 83 °C it slows itself down."), "Clean the fans and dust, raise the fan curve, or cap FPS to your screen's refresh rate."));
    }
    if let Some(t) = cpu_temp.filter(|t| *t >= 95.0) {
        out.push(v("heat-cpu", "Processor is overheating", format!("Peaked at {t:.0} °C, so it lowers its speed."), "Check the CPU cooler is seated and its fan spins; refresh thermal paste if it's old."));
    }
    if let Some(share) = vram.filter(|s| *s >= 0.95) {
        out.push(v("vram", "Graphics memory is full", format!("{:.0}% of video memory in use. That causes stutters when textures load.", share * 100.0), "Lower Texture Quality one step (in GTA: Settings, Graphics). FiveM servers with lots of custom cars use extra."));
    }
    if ram >= 0.92 {
        out.push(v("ram", "Memory is nearly full", format!("{:.0}% of RAM in use. Windows starts using the slow page file.", ram * 100.0), "Close the browser and other apps while playing, or add a game profile that closes them for you."));
    }
    match gpu {
        Some(g) if g >= 90.0 => out.push(v("gpu", "Your graphics card is the limit", format!("GPU at {g:.0}% while the CPU has room. That's normal and means the GPU is fully used."), "For more FPS lower resolution scaling, MSAA or shadows; everything else matters less.")),
        _ if max_core >= 92.0 && cpu < 75.0 => out.push(v("cpu-thread", "One processor core is maxed", format!("Busiest core at {max_core:.0}% while the CPU overall is at {cpu:.0}%. Games like GTA lean on one main thread."), "Lower Population Density, Distance Scaling and Extended Distance Scaling; close background apps.")),
        _ if cpu >= 90.0 => out.push(v("cpu", "The processor is the limit", format!("CPU at {cpu:.0}% overall."), "Close background apps (browser, launchers) or use a game profile; lower city density settings.")),
        _ => {}
    }
    if out.is_empty() {
        let gpu_text = gpu.map(|g| format!("GPU {g:.0}%, ")).unwrap_or_default();
        out.push(v("none", "Nothing is holding you back", format!("{gpu_text}CPU {cpu:.0}%. If FPS still feels low, it's likely capped (V-Sync or an FPS limit)."), "Check V-Sync and any FPS cap in the game and in NVIDIA settings."));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(cpu: f32, core: f32, gpu: f32) -> Sample {
        Sample { cpu, max_core: core, gpu: Some(gpu), vram_used: Some(4), vram_total: Some(10), ram_used: 8, ram_total: 32, ..Default::default() }
    }

    #[test]
    fn finds_gpu_cpu_thread_and_vram_limits() {
        assert_eq!(analyse(&[s(40.0, 70.0, 98.0); 10])[0].kind, "gpu");
        assert_eq!(analyse(&[s(45.0, 99.0, 60.0); 10])[0].kind, "cpu-thread");
        let mut full = s(40.0, 60.0, 70.0);
        full.vram_used = Some(99);
        full.vram_total = Some(100);
        assert_eq!(analyse(&[full; 10])[0].kind, "vram");
        assert_eq!(analyse(&[s(30.0, 50.0, 50.0); 10])[0].kind, "none");
        assert_eq!(analyse(&[s(30.0, 50.0, 50.0); 2])[0].kind, "idle");
    }

    #[test]
    fn heat_comes_first() {
        let mut hot = s(40.0, 70.0, 98.0);
        hot.gpu_temp = Some(88.0);
        let verdicts = analyse(&[hot; 10]);
        assert_eq!(verdicts[0].kind, "heat-gpu");
        assert_eq!(verdicts[1].kind, "gpu");
    }
}
