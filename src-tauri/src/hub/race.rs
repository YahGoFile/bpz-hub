//! Game sessions: apply a profile when a game starts (or on Get race-ready),
//! undo it all when the game closes. Also Get race-ready's checklist.

use super::{HubResult, HubState};
use bpz_core::games::profiles::{undo_summary, ActiveSession, GameProfile};
use bpz_core::optimize::power;
use bpz_core::process::{self, ProcInfo};
use serde::Serialize;
use tauri::AppHandle;

/// Applies a profile and remembers how to undo it.
pub fn apply(state: &HubState, game_id: &str, game_name: &str, profile: &GameProfile, procs: &[ProcInfo]) -> ActiveSession {
    let mut session = ActiveSession {
        game_id: game_id.into(),
        game_name: game_name.into(),
        started: bpz_core::now_secs(),
        previous_plan: None,
        closed: Vec::new(),
        smart_mix_was: None,
    };
    if let Some(plan) = &profile.power_plan {
        let current = power::active();
        if current.as_deref() != Some(plan.as_str()) && power::set_active(plan).is_ok() {
            session.previous_plan = current;
        }
    }
    for app in &profile.close_apps {
        let running = process::running_named(procs, &[app.as_str()]);
        if let Some(first) = running.first() {
            if !first.protected && process::close(app, false).is_ok() {
                session.closed.push((app.clone(), first.exe.clone()));
            }
        }
    }
    if profile.smart_mix {
        let mut settings = state.settings();
        session.smart_mix_was = Some(settings.smart_mix.enabled);
        if !settings.smart_mix.enabled {
            settings.smart_mix.enabled = true;
            let _ = state.save_settings(settings);
        }
    }
    session
}

/// Puts everything back. Returns what was undone, in words.
pub fn undo(state: &HubState, session: &ActiveSession) -> Vec<String> {
    if let Some(plan) = &session.previous_plan {
        let _ = power::set_active(plan);
    }
    for (_, exe) in &session.closed {
        if let Some(exe) = exe {
            let _ = process::open(&exe.to_string_lossy());
        }
    }
    if session.smart_mix_was == Some(false) {
        let mut settings = state.settings();
        settings.smart_mix.enabled = false;
        let _ = state.save_settings(settings);
    }
    undo_summary(session)
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Check {
    pub id: String,
    pub label: String,
    /// "ok", "warn", "fix"
    pub status: String,
    pub detail: String,
}

/// Get race-ready: what it would check and change (nothing changes yet).
#[tauri::command]
pub async fn race_check(app: AppHandle) -> HubResult<Vec<Check>> {
    super::blocking(move || {
        let state = super::state(&app);
        let settings = state.settings();
        let mut checks = Vec::new();
        let now = bpz_core::now_secs();
        let check = |id: &str, label: &str, status: &str, detail: String| Check { id: id.into(), label: label.into(), status: status.into(), detail };

        // Driver age.
        let cards = bpz_core::stats::gpu::read_cards();
        match cards.first() {
            Some(c) => match bpz_core::stats::gpu::driver_advice(c.driver_date, now) {
                Some(advice) => checks.push(check("driver", "Graphics driver", "warn", advice)),
                None => checks.push(check("driver", "Graphics driver", "ok", format!("{} driver is recent.", c.name))),
            },
            None => checks.push(check("driver", "Graphics driver", "warn", "Couldn't read the graphics driver.".into())),
        }
        // Server, ping, pure mode vs mods.
        let server = state.server.lock().ok().and_then(|s| s.status.clone());
        match &server {
            Some(s) if s.online => {
                let ping = s.ping_ms.map(|p| format!("{p:.0} ms")).unwrap_or("no ping".into());
                let status = if s.ping_ms.is_some_and(|p| p > 120.0) { "warn" } else { "ok" };
                checks.push(check("server", "Server", status, format!("{} is online, {}/{} players, {ping}.", s.name, s.players, s.max_players)));
                if s.pure_level > 0 {
                    let mods_on = bpz_core::fivem::app_dir().map(|a| bpz_core::fivem::mods::list(&a).iter().filter(|m| m.enabled && m.kind == "mods").count()).unwrap_or(0);
                    if mods_on > 0 {
                        checks.push(check("pure", "Pure mode", "warn", format!("The server is pure mode {}, and {mods_on} mods are on. They won't load; switch to your Clean set.", s.pure_level)));
                    } else {
                        checks.push(check("pure", "Pure mode", "ok", "No blocked mods are on.".into()));
                    }
                }
            }
            Some(s) => checks.push(check("server", "Server", "warn", format!("{} is offline (restarting?). Restart watch can join you when it's back.", s.name))),
            None => checks.push(check("server", "Server", "warn", "No server pinned yet. Add yours in FiveM.".into())),
        }
        // FiveM cache size.
        if let Some(app_dir) = bpz_core::fivem::app_dir() {
            let cache: u64 = ["data\\server-cache", "data\\server-cache-priv", "data\\cache"].iter().map(|d| dir_size(&app_dir.join(d))).sum();
            let gb = cache as f64 / 1e9;
            if gb > 5.0 {
                checks.push(check("cache", "FiveM cache", "fix", format!("{gb:.1} GB of server downloads. Clearing them can fix loading issues (Undo for 24 h).")));
            } else {
                checks.push(check("cache", "FiveM cache", "ok", format!("{gb:.1} GB, fine.")));
            }
        } else {
            checks.push(check("cache", "FiveM", "warn", "FiveM isn't installed in the usual place.".into()));
        }
        // Power plan.
        let plans = power::list().unwrap_or_default();
        match (plans.iter().find(|p| p.active), power::fastest(&plans)) {
            (Some(a), Some(f)) if a.guid != f.guid => checks.push(check("power", "Power plan", "fix", format!("On {}. Will switch to {} and switch back after.", a.name, f.name))),
            (Some(a), _) => checks.push(check("power", "Power plan", "ok", format!("On {}.", a.name))),
            _ => {}
        }
        // Apps to close.
        let procs = process::list(&mut sysinfo::System::new());
        let open: Vec<String> = settings.race_ready_close.iter().filter(|a| !process::running_named(&procs, &[a.as_str()]).is_empty()).cloned().collect();
        if open.is_empty() {
            checks.push(check("apps", "Background apps", "ok", "Nothing heavy open.".into()));
        } else {
            checks.push(check("apps", "Background apps", "fix", format!("Will close {} (reopened after).", open.join(", "))));
        }
        checks.push(check("mix", "Smart Mix", if settings.smart_mix.enabled { "ok" } else { "fix" }, if settings.smart_mix.enabled { "On.".into() } else { "Will turn on so Discord stays clear over the game.".into() }));
        Ok(checks)
    })
    .await
}

fn dir_size(path: &std::path::Path) -> u64 {
    match std::fs::symlink_metadata(path) {
        Ok(m) if m.is_dir() => std::fs::read_dir(path).map(|e| e.flatten().map(|e| dir_size(&e.path())).sum()).unwrap_or(0),
        Ok(m) => m.len(),
        Err(_) => 0,
    }
}

/// Applies the race-ready setup. Undone when GTA closes (or with race_undo).
#[tauri::command]
pub async fn race_go(app: AppHandle) -> HubResult<ActiveSession> {
    super::blocking(move || {
        let state = super::state(&app);
        let settings = state.settings();
        let plans = power::list().unwrap_or_default();
        let profile = GameProfile {
            enabled: true,
            close_apps: settings.race_ready_close.clone(),
            power_plan: power::fastest(&plans).map(|p| p.guid.clone()),
            smart_mix: true,
        };
        let mut sys = sysinfo::System::new();
        let procs = process::list(&mut sys);
        if let Some(previous) = state.session.lock().ok().and_then(|mut s| s.take()) {
            undo(&state, &previous);
        }
        let session = apply(&state, "fivem", "FiveM", &profile, &procs);
        if let Ok(mut s) = state.session.lock() {
            *s = Some(session.clone());
        }
        Ok(session)
    })
    .await
}

#[tauri::command(async)]
pub fn race_undo(app: tauri::AppHandle) -> Vec<String> {
    let state = crate::hub::state(&app);
    let session = state.session.lock().ok().and_then(|mut s| s.take());
    session.map(|s| undo(&state, &s)).unwrap_or_default()
}
