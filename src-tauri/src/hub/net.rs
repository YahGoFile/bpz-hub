use super::{blocking, HubResult, HubState};
use bpz_core::net::dns::{self, BenchResult, Provider};
use bpz_core::net::info::{self, Connection};
use bpz_core::net::ping::{self, PingStats, Target};
use bpz_core::net::speed::{self, SpeedProgress, SpeedResult};
use bpz_core::net::trace::{self, Breakdown, Hop};
use bpz_core::{cmd, json_store, HubError};
use serde::Serialize;
use std::io::{BufRead, BufReader};
use std::process::Stdio;
use std::sync::atomic::Ordering;
use tauri::ipc::Channel;
use tauri::{AppHandle, State};

#[tauri::command]
pub async fn net_connection() -> HubResult<Connection> {
    blocking(|| Ok(info::read())).await
}

#[tauri::command]
pub async fn net_speed_test(on_progress: Channel<SpeedProgress>, app: AppHandle) -> HubResult<SpeedResult> {
    blocking(move || {
        let state = super::state(&app);
        state.speed_cancel.store(false, Ordering::SeqCst);
        let result = speed::run(&|p| drop(on_progress.send(p)), &|| state.speed_cancel.load(Ordering::SeqCst))?;
        let path = state.file("speed-history.json");
        let mut history: Vec<SpeedResult> = json_store::load(&path);
        history.insert(0, result.clone());
        history.truncate(50);
        json_store::save(&path, &history)?;
        Ok(result)
    })
    .await
}

#[tauri::command]
pub fn net_cancel_speed(state: State<'_, HubState>) {
    state.speed_cancel.store(true, Ordering::SeqCst);
}

#[tauri::command]
pub fn net_speed_history(state: State<'_, HubState>) -> Vec<SpeedResult> {
    json_store::load(&state.file("speed-history.json"))
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TargetStatus {
    pub target: Target,
    pub history: Vec<(i64, Option<f64>)>,
    pub stats: PingStats,
    pub last: Option<f64>,
}

/// Every monitored target (plus the pinned FiveM server) with its last hour.
pub fn targets(state: &HubState) -> Vec<Target> {
    let settings = state.settings();
    let mut out = Vec::new();
    if let Some(endpoint) = state.server.lock().ok().and_then(|s| s.status.as_ref().and_then(|x| x.endpoint.clone())) {
        out.push(Target { name: settings.server_name.clone().unwrap_or("FiveM server".into()), address: endpoint });
    }
    out.extend(settings.ping_targets);
    out
}

#[tauri::command]
pub fn net_pings(state: State<'_, HubState>) -> Vec<TargetStatus> {
    let pings = state.pings.lock().map(|p| p.clone()).unwrap_or_default();
    targets(&state)
        .into_iter()
        .map(|target| {
            let history: Vec<(i64, Option<f64>)> = pings.get(&target.address).map(|h| h.iter().copied().collect()).unwrap_or_default();
            let recent: Vec<Option<f64>> = history.iter().rev().take(20).map(|(_, p)| *p).collect();
            TargetStatus { stats: ping::stats(&recent), last: history.last().and_then(|(_, p)| *p), target, history }
        })
        .collect()
}

#[tauri::command]
pub fn net_set_targets(targets: Vec<Target>, state: State<'_, HubState>) -> HubResult<()> {
    for t in &targets {
        if !t.address.contains(':') {
            return Err(HubError::msg(format!("{} needs a port, like example.com:443 or 1.2.3.4:30120.", t.address)));
        }
    }
    let mut settings = state.settings();
    settings.ping_targets = targets;
    state.save_settings(settings)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TraceResult {
    pub host: String,
    pub hops: Vec<Hop>,
    pub breakdown: Option<Breakdown>,
}

/// Lag finder: streams each hop as tracert finds it (up to about 30 s).
#[tauri::command]
pub async fn net_trace(host: String, on_hop: Channel<Hop>, app: AppHandle) -> HubResult<TraceResult> {
    let host = host.trim().split(':').next().unwrap_or("").to_string();
    if host.is_empty() || !host.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-') {
        return Err(HubError::msg("Enter a server address like 1.2.3.4 or example.com."));
    }
    blocking(move || {
        let state = super::state(&app);
        if state.trace_running.swap(true, Ordering::SeqCst) {
            return Err(HubError::msg("A route check is already running."));
        }
        let result = (|| {
            let target_ip = std::net::ToSocketAddrs::to_socket_addrs(&(host.as_str(), 80)).ok().and_then(|mut a| a.next()).map(|a| a.ip().to_string());
            let mut child = cmd::hidden("tracert")
                .args(["-d", "-w", "700", "-h", "24", &host])
                .stdout(Stdio::piped())
                .spawn()
                .map_err(|e| HubError::msg(format!("Couldn't run tracert: {e}")))?;
            let mut hops = Vec::new();
            if let Some(out) = child.stdout.take() {
                for line in BufReader::new(out).lines().map_while(Result::ok) {
                    if let Some(hop) = trace::parse_hop(&line) {
                        let _ = on_hop.send(hop.clone());
                        hops.push(hop);
                    }
                }
            }
            let _ = child.wait();
            trace::label(&mut hops, target_ip.as_deref());
            Ok(TraceResult { breakdown: trace::breakdown(&hops), hops, host: host.clone() })
        })();
        state.trace_running.store(false, Ordering::SeqCst);
        result
    })
    .await
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DnsOverview {
    pub adapter: Option<String>,
    /// Servers in use now, and whether they were set by hand (false = from the router).
    pub current: Vec<String>,
    pub manual: bool,
    pub presets: Vec<Provider>,
}

#[tauri::command]
pub async fn net_dns() -> HubResult<DnsOverview> {
    blocking(|| {
        let active = info::read().active;
        let adapter = active.as_ref().map(|a| a.name.clone());
        let (manual, from_netsh) = adapter
            .as_deref()
            .and_then(|a| cmd::run_lenient("netsh", &["interface", "ipv4", "show", "dnsservers", a]).ok())
            .map(|o| dns::parse_netsh_dns(&o))
            .unwrap_or((false, Vec::new()));
        let current = if from_netsh.is_empty() { active.map(|a| a.dns.into_iter().filter(|d| d.parse::<std::net::Ipv4Addr>().is_ok()).collect()).unwrap_or_default() } else { from_netsh };
        Ok(DnsOverview { adapter, current, manual, presets: dns::presets() })
    })
    .await
}

/// Times each DNS server (a few seconds).
#[tauri::command]
pub async fn net_dns_bench(servers: Vec<String>) -> HubResult<Vec<BenchResult>> {
    let list: Vec<std::net::Ipv4Addr> = servers
        .iter()
        .map(|s| s.trim().parse().ok())
        .collect::<Option<Vec<_>>>()
        .filter(|l| !l.is_empty() && l.len() <= 8)
        .ok_or_else(|| HubError::msg("Only IPv4 addresses can be tested."))?;
    let jobs: Vec<_> = list.into_iter().map(|ip| tauri::async_runtime::spawn_blocking(move || dns::benchmark(ip))).collect();
    let mut out = Vec::new();
    for job in jobs {
        out.push(job.await.map_err(|e| HubError::msg(e.to_string()))?);
    }
    Ok(out)
}

/// servers = "1.1.1.1,1.0.0.1" or "auto" (from the router again). Asks Windows for admin once.
#[tauri::command]
pub async fn net_dns_set(adapter: String, servers: String) -> HubResult<()> {
    blocking(move || {
        if servers != "auto" && dns::valid_servers(&servers).is_none() {
            return Err(HubError::msg("Only IPv4 addresses can be used."));
        }
        let known = info::read().adapters.iter().any(|a| a.name == adapter);
        if !known || adapter.contains('"') {
            return Err(HubError::msg("That network adapter isn't connected."));
        }
        crate::admin_helper::run_dns_elevated(&adapter, &servers)
    })
    .await
}
