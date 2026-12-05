//! Speed test against Cloudflare's public speed test servers.

use crate::error::{HubError, Result};
use serde::{Deserialize, Serialize};
use std::io::Read;
use std::time::{Duration, Instant};

const BASE: &str = "https://speed.cloudflare.com";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SpeedResult {
    pub at: i64,
    pub download_mbps: f64,
    pub upload_mbps: f64,
    pub ping_ms: f64,
    pub jitter_ms: f64,
    pub server: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SpeedProgress {
    /// "ping", "download", "upload"
    pub phase: String,
    /// Current speed (Mbps) or ping (ms).
    pub value: f64,
    /// 0..1 through the whole test.
    pub done: f64,
}

pub fn mbps(bytes: u64, secs: f64) -> f64 {
    if secs <= 0.0 { 0.0 } else { bytes as f64 * 8.0 / secs / 1_000_000.0 }
}

/// About 20 seconds. `cancel` returning true stops it early.
pub fn run(progress: &dyn Fn(SpeedProgress), cancel: &dyn Fn() -> bool) -> Result<SpeedResult> {
    let agent = super::agent(20);
    let fail = |e: ureq::Error| HubError::msg(format!("Speed test couldn't reach Cloudflare: {e}"));

    // Ping: small requests, time to first byte.
    let mut pings = Vec::new();
    let mut server = String::from("Cloudflare");
    for i in 0..12 {
        let start = Instant::now();
        let response = agent.get(format!("{BASE}/__down?bytes=0")).call().map_err(fail)?;
        pings.push(Some(start.elapsed().as_secs_f64() * 1000.0));
        if i == 0 {
            if let Some(colo) = response.headers().get("cf-meta-colo").and_then(|v| v.to_str().ok()) {
                server = format!("Cloudflare {colo}");
            }
        }
        progress(SpeedProgress { phase: "ping".into(), value: pings.iter().flatten().copied().fold(f64::MAX, f64::min), done: 0.1 * (i + 1) as f64 / 12.0 });
    }
    let ping = super::ping::stats(&pings);

    // Download: bigger and bigger chunks for about 8 seconds.
    let mut total = 0u64;
    let started = Instant::now();
    let mut size = 1_000_000u64;
    let mut buf = vec![0u8; 64 * 1024];
    while started.elapsed() < Duration::from_secs(8) && !cancel() {
        let response = agent.get(format!("{BASE}/__down?bytes={size}")).call().map_err(fail)?;
        let mut reader = response.into_body().into_reader();
        loop {
            let n = reader.read(&mut buf).map_err(|e| HubError::msg(format!("Download stopped: {e}")))?;
            if n == 0 {
                break;
            }
            total += n as u64;
            if total % (1 << 20) < n as u64 {
                let secs = started.elapsed().as_secs_f64();
                progress(SpeedProgress { phase: "download".into(), value: mbps(total, secs), done: 0.1 + 0.5 * (secs / 8.0).min(1.0) });
            }
            if started.elapsed() > Duration::from_secs(9) || cancel() {
                break;
            }
        }
        size = (size * 2).min(100_000_000);
    }
    let download = mbps(total, started.elapsed().as_secs_f64());

    // Upload: send chunks for about 6 seconds.
    let chunk = vec![0u8; 2_000_000];
    let mut sent = 0u64;
    let started = Instant::now();
    while started.elapsed() < Duration::from_secs(6) && !cancel() {
        agent.post(format!("{BASE}/__up")).send(&chunk[..]).map_err(fail)?;
        sent += chunk.len() as u64;
        let secs = started.elapsed().as_secs_f64();
        progress(SpeedProgress { phase: "upload".into(), value: mbps(sent, secs), done: 0.6 + 0.4 * (secs / 6.0).min(1.0) });
    }
    if cancel() {
        return Err(HubError::msg("Speed test stopped."));
    }
    Ok(SpeedResult {
        at: crate::now_secs(),
        download_mbps: download,
        upload_mbps: mbps(sent, started.elapsed().as_secs_f64()),
        ping_ms: ping.min.unwrap_or(0.0),
        jitter_ms: ping.jitter.unwrap_or(0.0),
        server,
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn mbps_math() {
        assert_eq!(super::mbps(12_500_000, 1.0), 100.0);
        assert_eq!(super::mbps(1, 0.0), 0.0);
    }
}
