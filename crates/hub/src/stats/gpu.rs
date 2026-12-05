//! Graphics card: live numbers from nvidia-smi (NVIDIA), name and driver from Windows.

use crate::cmd;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct GpuLive {
    pub name: String,
    pub driver: String,
    pub usage: f32,
    pub temp: Option<f32>,
    pub vram_used: u64,
    pub vram_total: u64,
    pub power_watts: Option<f32>,
    pub clock_mhz: Option<u32>,
    pub fan: Option<f32>,
}

pub fn find_nvidia_smi() -> Option<String> {
    ["nvidia-smi", "C:\\Windows\\System32\\nvidia-smi.exe", "C:\\Program Files\\NVIDIA Corporation\\NVSMI\\nvidia-smi.exe"]
        .into_iter()
        .find(|p| cmd::run(p, &["-L"]).is_ok())
        .map(String::from)
}

const QUERY: &str = "--query-gpu=name,driver_version,utilization.gpu,temperature.gpu,memory.used,memory.total,power.draw,clocks.gr,fan.speed";

pub fn read_nvidia(tool: &str) -> Option<GpuLive> {
    let out = cmd::run(tool, &[QUERY, "--format=csv,noheader,nounits"]).ok()?;
    parse_nvidia(&out)
}

/// First GPU line of nvidia-smi CSV. "[N/A]" fields become None.
pub fn parse_nvidia(output: &str) -> Option<GpuLive> {
    let line = output.lines().find(|l| !l.trim().is_empty())?;
    let f: Vec<&str> = line.split(',').map(str::trim).collect();
    if f.len() < 9 {
        return None;
    }
    let num = |s: &str| s.parse::<f32>().ok();
    let mib = |s: &str| s.parse::<f64>().map(|m| (m * 1024.0 * 1024.0) as u64).unwrap_or(0);
    Some(GpuLive {
        name: f[0].to_string(),
        driver: f[1].to_string(),
        usage: num(f[2]).unwrap_or(0.0),
        temp: num(f[3]),
        vram_used: mib(f[4]),
        vram_total: mib(f[5]),
        power_watts: num(f[6]),
        clock_mhz: num(f[7]).map(|c| c as u32),
        fan: num(f[8]),
    })
}

/// Name, driver version and driver date for every graphics card (any brand).
#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct GpuInfo {
    pub name: String,
    pub driver_version: String,
    /// Seconds since 1970, if Windows knows it.
    pub driver_date: Option<i64>,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Cim {
    name: Option<String>,
    driver_version: Option<String>,
    driver_date: Option<serde_json::Value>,
}

pub fn read_cards() -> Vec<GpuInfo> {
    cmd::run(
        "powershell",
        &["-NoProfile", "-NonInteractive", "-Command", "Get-CimInstance Win32_VideoController | Select-Object Name,DriverVersion,DriverDate | ConvertTo-Json -Compress"],
    )
    .map(|o| parse_cards(&o))
    .unwrap_or_default()
}

/// PowerShell gives one object or an array; dates look like "/Date(1690848000000)/".
pub fn parse_cards(json: &str) -> Vec<GpuInfo> {
    let value: serde_json::Value = match serde_json::from_str(json.trim()) {
        Ok(v) => v,
        Err(_) => return Vec::new(),
    };
    let items = match value {
        serde_json::Value::Array(a) => a,
        other => vec![other],
    };
    items
        .into_iter()
        .filter_map(|v| serde_json::from_value::<Cim>(v).ok())
        .filter(|c| c.name.as_deref().is_some_and(|n| !n.contains("Basic Display") && !n.contains("Virtual")))
        .map(|c| GpuInfo {
            name: c.name.unwrap_or_default(),
            driver_version: c.driver_version.unwrap_or_default(),
            driver_date: c.driver_date.and_then(|d| match d {
                serde_json::Value::String(s) => s.trim_start_matches("/Date(").split(')').next().and_then(|n| n.parse::<i64>().ok()).map(|ms| ms / 1000),
                serde_json::Value::Object(o) => o.get("value").and_then(|v| v.as_str()).and_then(|s| s.trim_start_matches("/Date(").split(')').next()?.parse::<i64>().ok()).map(|ms| ms / 1000),
                _ => None,
            }),
        })
        .collect()
}

/// NVIDIA's Windows version "31.0.15.5222" is driver 552.22.
pub fn nvidia_friendly_version(windows_version: &str) -> Option<String> {
    let digits: String = windows_version.chars().filter(char::is_ascii_digit).collect();
    if digits.len() < 5 {
        return None;
    }
    let last5 = &digits[digits.len() - 5..];
    Some(format!("{}.{}", &last5[..3], &last5[3..]))
}

/// Plain advice from the driver's age.
pub fn driver_advice(date: Option<i64>, now: i64) -> Option<String> {
    let days = (now - date?) / 86_400;
    if days > 180 {
        Some(format!("Your graphics driver is about {} months old. New drivers often fix FiveM crashes and add FPS.", days / 30))
    } else if days > 90 {
        Some(format!("Driver is {} months old. Worth checking for an update.", days / 30))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_nvidia_smi_csv() {
        let g = parse_nvidia("NVIDIA GeForce RTX 4070, 566.36, 97, 71, 9123, 12282, 187.40, 2730, 54\n").unwrap();
        assert_eq!(g.name, "NVIDIA GeForce RTX 4070");
        assert_eq!(g.usage, 97.0);
        assert_eq!(g.temp, Some(71.0));
        assert_eq!(g.vram_total, 12282 * 1024 * 1024);
        let laptop = parse_nvidia("NVIDIA GeForce RTX 3060 Laptop GPU, 552.22, 3, 45, 300, 6144, [N/A], 210, [N/A]").unwrap();
        assert_eq!(laptop.power_watts, None);
        assert_eq!(laptop.fan, None);
        assert!(parse_nvidia("garbage").is_none());
    }

    #[test]
    fn parses_cim_cards_and_versions() {
        let one = r#"{"Name":"NVIDIA GeForce RTX 4070","DriverVersion":"32.0.15.6636","DriverDate":"/Date(1733011200000)/"}"#;
        let cards = parse_cards(one);
        assert_eq!(cards[0].driver_date, Some(1_733_011_200));
        assert_eq!(nvidia_friendly_version(&cards[0].driver_version).as_deref(), Some("566.36"));
        let two = r#"[{"Name":"Microsoft Basic Display Adapter","DriverVersion":"1"},{"Name":"AMD Radeon RX 7800 XT","DriverVersion":"31.0.24027.1012","DriverDate":null}]"#;
        let cards = parse_cards(two);
        assert_eq!(cards.len(), 1);
        assert_eq!(cards[0].driver_date, None);
        assert!(driver_advice(Some(0), 200 * 86_400).unwrap().contains("6 months"));
        assert!(driver_advice(Some(0), 10 * 86_400).is_none());
    }
}
