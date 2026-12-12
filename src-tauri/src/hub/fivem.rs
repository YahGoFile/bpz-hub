use super::{blocking, HubResult, HubState};
use bpz_core::fivem::crash::{self, CrashReport};
use bpz_core::fivem::mods::{self, ModItem, ModSets};
use bpz_core::fivem::server::{self, ServerRef, ServerStatus};
use super::SavedServer;
use bpz_core::fivem::watch::{self, Session, Week};
use bpz_core::fivem::{self as core_fivem, gta};
use bpz_core::{json_store, process, HubError};
use serde::Serialize;
use std::path::PathBuf;
use tauri::{AppHandle, State};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FivemOverview {
    pub installed: bool,
    pub running: bool,
    pub game_running: bool,
    pub server_code: Option<String>,
    pub servers: Vec<SavedServer>,
    pub server: Option<ServerStatus>,
    pub server_error: Option<String>,
    pub restart_schedule: Vec<u32>,
    pub next_restart: Option<i64>,
    pub crew: Vec<String>,
    pub crew_online: Vec<String>,
    pub auto_join: bool,
    pub week: Week,
    /// (time, players) for the last 24 h, for the little chart.
    pub players_24h: Vec<(i64, u32)>,
}

pub fn sessions(state: &HubState) -> Vec<Session> {
    json_store::load(&state.file("fivem-sessions.json"))
}

#[tauri::command(async)]
pub fn fivem_overview(utc_offset: i64, app: tauri::AppHandle) -> FivemOverview {
    let state = crate::hub::state(&app);
    let settings = state.settings();
    let procs = process::list(&mut sysinfo::System::new());
    let live = state.server.lock();
    let (status, error, schedule, crew_online, players) = match &live {
        Ok(l) => {
            let now = bpz_core::now_secs();
            (
                l.status.clone(),
                l.error.clone(),
                watch::restart_schedule(&l.history.restarts, utc_offset),
                l.crew_online.clone(),
                l.history.samples.iter().filter(|s| s.at > now - 86_400).map(|s| (s.at, s.players)).collect(),
            )
        }
        Err(_) => (None, None, Vec::new(), Vec::new(), Vec::new()),
    };
    drop(live);
    let now = bpz_core::now_secs();
    FivemOverview {
        installed: core_fivem::install_dir().is_some(),
        running: procs.iter().any(|p| core_fivem::is_fivem_process(&p.name)),
        game_running: procs.iter().any(|p| core_fivem::is_game_process(&p.name)),
        server_code: settings.server_code.clone(),
        servers: settings.servers.clone(),
        server: status,
        server_error: error,
        next_restart: watch::next_restart(&schedule, now, utc_offset),
        restart_schedule: schedule,
        crew: settings.crew.clone(),
        crew_online,
        auto_join: settings.auto_join,
        week: watch::week(&sessions(&state), now, utc_offset),
        players_24h: players,
    }
}

/// Fetches the server now (the watcher also does every 30 s).
pub fn refresh(state: &HubState) -> HubResult<ServerStatus> {
    let settings = state.settings();
    let stored = settings.server_code.clone().ok_or_else(|| HubError::msg("Add your server first."))?;
    let target = ServerRef::from_stored(&stored).ok_or_else(|| HubError::msg("The saved server link looks broken. Add it again."))?;
    let result = server::fetch(&target, settings.server_name.as_deref());
    let mut live = state.server.lock().map_err(|_| HubError::msg("Busy"))?;
    live.last_fetch = bpz_core::now_secs();
    match result {
        Ok(status) => {
            // Keep the saved name in step with what the server calls itself now.
            if status.online && settings.server_name.as_deref() != Some(status.name.as_str()) && status.name != stored {
                let mut next = settings.clone();
                next.server_name = Some(status.name.clone());
                if let Some(saved) = next.servers.iter_mut().find(|s| s.id == stored) {
                    saved.name = status.name.clone();
                }
                drop(live);
                let _ = state.save_settings(next);
                live = state.server.lock().map_err(|_| HubError::msg("Busy"))?;
            }
            live.crew_online = status.player_list.as_deref().map(|p| watch::crew_online(p, &settings.crew)).unwrap_or_default();
            live.status = Some(status.clone());
            live.error = None;
            Ok(status)
        }
        Err(e) => {
            live.error = Some(e.to_string());
            Err(e)
        }
    }
}

#[tauri::command]
pub async fn fivem_refresh(app: AppHandle) -> HubResult<ServerStatus> {
    blocking(move || refresh(&super::state(&app))).await
}

fn parse(input: &str) -> HubResult<ServerRef> {
    server::parse_input(input).ok_or_else(|| {
        HubError::msg("That doesn't look like a server. Paste its cfx.re/join link, the code (like abc123) or its IP:port.")
    })
}

/// Looks a server up without saving it (the "Found: Server name" preview).
#[tauri::command]
pub async fn fivem_lookup(input: String) -> HubResult<ServerStatus> {
    blocking(move || {
        let target = parse(&input)?;
        let status = server::fetch(&target, None)?;
        if !status.online {
            return Err(HubError::msg(match target {
                ServerRef::Code(_) => "Couldn't find that server. Check the code; if the server is restarting, try again in a minute.",
                ServerRef::Address(_) => "Nothing answered at that address. Check the IP and port, or try again if it's restarting.",
            }));
        }
        Ok(status)
    })
    .await
}

/// Pins a server (adds it to the saved list too). Its real name is used everywhere.
pub fn pin(state: &HubState, target: &ServerRef, name: &str) -> HubResult<()> {
    let stored = target.stored();
    let mut settings = state.settings();
    if settings.server_code.as_deref() != Some(stored.as_str()) {
        if let Ok(mut live) = state.server.lock() {
            *live = Default::default();
        }
        let _ = std::fs::remove_file(state.file("server-history.json"));
    }
    settings.server_code = Some(stored.clone());
    settings.server_name = Some(name.to_string());
    match settings.servers.iter_mut().find(|s| s.id == stored) {
        Some(s) => s.name = name.to_string(),
        None => settings.servers.push(SavedServer { id: stored, name: name.to_string() }),
    }
    state.save_settings(settings)
}

#[tauri::command]
pub async fn fivem_set_server(input: String, app: AppHandle) -> HubResult<ServerStatus> {
    blocking(move || {
        let state = super::state(&app);
        let target = parse(&input)?;
        let status = server::fetch(&target, None)?;
        if !status.online {
            return Err(HubError::msg("Couldn't find that server right now. Check the link; if it's restarting, try again in a minute."));
        }
        pin(&state, &target, &status.name)?;
        // Use the answer we already have instead of asking the server again.
        if let Ok(mut live) = state.server.lock() {
            let crew = state.settings().crew;
            live.crew_online = status.player_list.as_deref().map(|p| watch::crew_online(p, &crew)).unwrap_or_default();
            live.status = Some(status.clone());
            live.error = None;
            live.last_fetch = bpz_core::now_secs();
        }
        Ok(status)
    })
    .await
}

/// Switches to a saved server.
#[tauri::command]
pub async fn fivem_pin(id: String, app: AppHandle) -> HubResult<()> {
    blocking(move || {
        let state = super::state(&app);
        let name = state.settings().servers.iter().find(|s| s.id == id).map(|s| s.name.clone()).ok_or_else(|| HubError::msg("That server isn't saved."))?;
        pin(&state, &parse(&id)?, &name)?;
        let _ = refresh(&state);
        Ok(())
    })
    .await
}

/// "Tell me when there's a slot" on a full server. Turns itself off once one opens.
#[tauri::command]
pub fn fivem_slot_watch(on: bool, state: State<'_, HubState>) -> bool {
    state.slot_watch.store(on, std::sync::atomic::Ordering::Relaxed);
    on
}

#[tauri::command]
pub fn fivem_slot_watching(state: State<'_, HubState>) -> bool {
    state.slot_watch.load(std::sync::atomic::Ordering::Relaxed)
}

#[tauri::command(async)]
pub fn fivem_forget_server(id: String, app: tauri::AppHandle) -> HubResult<()> {
    let state = crate::hub::state(&app);
    let mut settings = state.settings();
    settings.servers.retain(|s| s.id != id);
    if settings.server_code.as_deref() == Some(id.as_str()) {
        let next = settings.servers.first().cloned();
        settings.server_code = next.as_ref().map(|s| s.id.clone());
        settings.server_name = next.map(|s| s.name);
        if let Ok(mut live) = state.server.lock() {
            *live = Default::default();
        }
    }
    state.save_settings(settings)
}

/// What FiveM opens to join the pinned server.
pub fn connect_url(state: &HubState) -> HubResult<String> {
    let stored = state.settings().server_code.ok_or_else(|| HubError::msg("Add your server first."))?;
    Ok(parse(&stored)?.connect_url())
}

#[tauri::command(async)]
pub fn fivem_join(app: tauri::AppHandle) -> HubResult<()> {
    let state = crate::hub::state(&app);
    process::open_via_explorer(&connect_url(&state)?)
}

#[tauri::command(async)]
pub fn fivem_launch() -> HubResult<()> {
    let dir = core_fivem::install_dir().ok_or_else(|| HubError::msg("FiveM isn't installed in the usual place."))?;
    process::open_via_explorer(&dir.join("FiveM.exe").to_string_lossy())
}

/// Press play: make this saved server the main one and join it straight away.
#[tauri::command(async)]
pub fn fivem_play(id: String, app: tauri::AppHandle) -> HubResult<()> {
    let state = crate::hub::state(&app);
    let name = state.settings().servers.iter().find(|s| s.id == id).map(|s| s.name.clone()).ok_or_else(|| HubError::msg("That server isn't saved."))?;
    let target = parse(&id)?;
    if state.settings().server_code.as_deref() != Some(id.as_str()) {
        pin(&state, &target, &name)?;
    }
    process::open_via_explorer(&target.connect_url())
}

/// One row in "My servers".
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ServerRow {
    pub id: String,
    pub name: String,
    pub online: bool,
    pub players: u32,
    pub max_players: u32,
    pub ping_ms: Option<f64>,
    pub main: bool,
}

/// Quick status for every saved server, checked side by side.
#[tauri::command(async)]
pub fn fivem_servers(app: tauri::AppHandle) -> Vec<ServerRow> {
    let state = crate::hub::state(&app);
    let settings = state.settings();
    let main = settings.server_code.clone();
    std::thread::scope(|scope| {
        let jobs: Vec<_> = settings
            .servers
            .iter()
            .map(|sv| {
                let sv = sv.clone();
                let main = main.clone();
                scope.spawn(move || {
                    let status = parse(&sv.id).ok().and_then(|r| server::fetch(&r, Some(&sv.name)).ok());
                    match status {
                        Some(s) => ServerRow { id: sv.id.clone(), name: if s.name.is_empty() { sv.name.clone() } else { s.name.clone() }, online: s.online, players: s.players, max_players: s.max_players, ping_ms: s.ping_ms, main: main.as_deref() == Some(sv.id.as_str()) },
                        None => ServerRow { id: sv.id.clone(), name: sv.name.clone(), online: false, players: 0, max_players: 0, ping_ms: None, main: main.as_deref() == Some(sv.id.as_str()) },
                    }
                })
            })
            .collect();
        jobs.into_iter().filter_map(|j| j.join().ok()).collect()
    })
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModsOverview {
    pub app_dir: Option<PathBuf>,
    pub items: Vec<ModItem>,
    pub sets: ModSets,
    pub fivem_running: bool,
}

fn app_dir() -> HubResult<PathBuf> {
    core_fivem::app_dir().ok_or_else(|| HubError::msg("FiveM isn't installed in the usual place."))
}

fn ensure_closed() -> HubResult<()> {
    let procs = process::list(&mut sysinfo::System::new());
    if procs.iter().any(|p| core_fivem::is_fivem_process(&p.name)) {
        return Err(HubError::msg("Close FiveM first; mods can't be moved while it's open."));
    }
    Ok(())
}

#[tauri::command(async)]
pub fn fivem_mods(app: tauri::AppHandle) -> ModsOverview {
    let state = crate::hub::state(&app);
    let app_dir = core_fivem::app_dir();
    let procs = process::list(&mut sysinfo::System::new());
    ModsOverview {
        items: app_dir.as_deref().map(mods::list).unwrap_or_default(),
        app_dir,
        sets: json_store::load(&state.file("mod-sets.json")),
        fivem_running: procs.iter().any(|p| core_fivem::is_fivem_process(&p.name)),
    }
}

#[tauri::command(async)]
pub fn fivem_mod_toggle(id: String, enabled: bool) -> HubResult<()> {
    ensure_closed()?;
    mods::set_enabled(&app_dir()?, &id, enabled)
}

#[tauri::command]
pub fn fivem_mod_set_save(name: String, ids: Vec<String>, state: State<'_, HubState>) -> HubResult<ModSets> {
    let name = name.trim().to_string();
    if name.is_empty() {
        return Err(HubError::msg("Give the set a name."));
    }
    let path = state.file("mod-sets.json");
    let mut sets: ModSets = json_store::load(&path);
    sets.sets.insert(name.clone(), ids);
    sets.active = Some(name);
    json_store::save(&path, &sets)?;
    Ok(sets)
}

#[tauri::command]
pub fn fivem_mod_set_delete(name: String, state: State<'_, HubState>) -> HubResult<ModSets> {
    let path = state.file("mod-sets.json");
    let mut sets: ModSets = json_store::load(&path);
    sets.sets.remove(&name);
    if sets.active.as_deref() == Some(name.as_str()) {
        sets.active = None;
    }
    json_store::save(&path, &sets)?;
    Ok(sets)
}

/// Switches to a set. Returns the mods that were on before (for Undo).
#[tauri::command(async)]
pub fn fivem_mod_set_apply(name: String, app: tauri::AppHandle) -> HubResult<Vec<String>> {
    let state = crate::hub::state(&app);
    ensure_closed()?;
    let path = state.file("mod-sets.json");
    let mut sets: ModSets = json_store::load(&path);
    let wanted = sets.sets.get(&name).cloned().ok_or_else(|| HubError::msg("That set is gone."))?;
    let before = mods::apply(&app_dir()?, &wanted)?;
    sets.active = Some(name);
    json_store::save(&path, &sets)?;
    Ok(before)
}

/// Turns on exactly these mods (Undo for a set switch).
#[tauri::command(async)]
pub fn fivem_mods_restore(ids: Vec<String>) -> HubResult<()> {
    ensure_closed()?;
    mods::apply(&app_dir()?, &ids).map(|_| ())
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Crashes {
    pub reports: Vec<CrashReport>,
    pub dumps: usize,
    pub dump_bytes: u64,
}

#[tauri::command]
pub async fn fivem_crashes() -> HubResult<Crashes> {
    blocking(|| {
        let dir = app_dir()?;
        let (reports, dumps, dump_bytes) = crash::scan(&dir, 8);
        Ok(Crashes { reports, dumps, dump_bytes })
    })
    .await
}

/// What One-click fix would close (so Ray can say yes first).
#[tauri::command(async)]
pub fn fivem_fix_plan() -> Vec<String> {
    let procs = process::list(&mut sysinfo::System::new());
    let mut names: Vec<String> = procs.iter().filter(|p| core_fivem::is_fivem_process(&p.name)).map(|p| p.name.clone()).collect();
    names.sort();
    names.dedup();
    names
}

/// Closes FiveM, GTA and Rockstar's launcher (the UI then clears the cache and relaunches).
#[tauri::command]
pub async fn fivem_fix_close() -> HubResult<usize> {
    blocking(|| {
        let names = fivem_fix_plan();
        for name in &names {
            let _ = process::close(name, false);
        }
        std::thread::sleep(std::time::Duration::from_secs(3));
        let still = fivem_fix_plan();
        for name in &still {
            let _ = process::close(name, true);
        }
        Ok(names.len())
    })
    .await
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GtaOverview {
    /// Settings files found (FiveM's own copy and GTA's).
    pub files: Vec<gta::SettingsFile>,
    pub current: Option<String>,
    pub presets: Vec<gta::Preset>,
    pub has_backup: bool,
    pub game_running: bool,
    /// Preset Wain Hub keeps in place, if any.
    pub keep: Option<String>,
    /// Preset waiting for the game to close, if any.
    pub pending: Option<String>,
}

pub fn game_running() -> bool {
    process::list(&mut sysinfo::System::new()).iter().any(|p| core_fivem::is_game_process(&p.name))
}

pub fn gta_backups(state: &HubState) -> PathBuf {
    state.file("gta-backups")
}

#[tauri::command(async)]
pub fn fivem_gta(app: tauri::AppHandle) -> GtaOverview {
    let state = crate::hub::state(&app);
    let files = gta::settings_files();
    GtaOverview {
        current: gta::detect_all(&files).map(String::from),
        has_backup: gta::has_backup(&files, &gta_backups(&state)),
        files,
        presets: gta::PRESETS.to_vec(),
        game_running: game_running(),
        keep: state.settings().gta_keep,
        pending: state.gta_pending.lock().ok().and_then(|p| p.clone()),
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GtaApplied {
    /// Settings changed across all files (0 when queued).
    pub changed: usize,
    /// How many files were written (FiveM's and GTA's).
    pub files: usize,
    /// The game was open: applied as soon as it closes instead (GTA
    /// rewrites its settings on exit, so writing now would be lost).
    pub queued: bool,
}

fn check_preset(id: &str) -> HubResult<()> {
    if gta::PRESETS.iter().any(|p| p.id == id) {
        Ok(())
    } else {
        Err(HubError::msg("Unknown preset."))
    }
}

/// Keep a preset in place (None = stop). Applies it now if the game is closed.
#[tauri::command(async)]
pub fn fivem_gta_keep(preset: Option<String>, app: tauri::AppHandle) -> HubResult<()> {
    let state = crate::hub::state(&app);
    if let Some(id) = &preset {
        check_preset(id)?;
    }
    let mut settings = state.settings();
    settings.gta_keep = preset.clone();
    state.save_settings(settings)?;
    if let Some(id) = preset {
        if game_running() {
            if let Ok(mut p) = state.gta_pending.lock() {
                *p = Some(id);
            }
        } else {
            gta::keep_all(&gta::settings_files(), &gta_backups(&state), &id)?;
        }
    }
    Ok(())
}

#[tauri::command(async)]
pub fn fivem_gta_apply(preset: String, app: tauri::AppHandle) -> HubResult<GtaApplied> {
    let state = crate::hub::state(&app);
    check_preset(&preset)?;
    let files = gta::settings_files();
    if files.is_empty() {
        return Err(HubError::msg("Couldn't find GTA's or FiveM's graphics settings. Start FiveM once so it creates them."));
    }
    if game_running() {
        if let Ok(mut p) = state.gta_pending.lock() {
            *p = Some(preset);
        }
        return Ok(GtaApplied { changed: 0, files: files.len(), queued: true });
    }
    let changed = gta::apply_all(&files, &gta_backups(&state), &preset)?;
    if let Ok(mut p) = state.gta_pending.lock() {
        *p = None;
    }
    Ok(GtaApplied { changed, files: files.len(), queued: false })
}

#[tauri::command(async)]
pub fn fivem_gta_restore(app: tauri::AppHandle) -> HubResult<()> {
    let state = crate::hub::state(&app);
    if game_running() {
        return Err(HubError::msg("Close FiveM or GTA first. It rewrites its settings when it closes."));
    }
    if let Ok(mut p) = state.gta_pending.lock() {
        *p = None;
    }
    gta::restore_all(&gta::settings_files(), &gta_backups(&state)).map(|_| ())
}

#[tauri::command]
pub fn fivem_heatmap(utc_offset: i64, state: State<'_, HubState>) -> watch::Heatmap {
    let samples = state.server.lock().map(|s| s.history.samples.clone()).unwrap_or_default();
    watch::heatmap(&samples, utc_offset)
}

#[tauri::command]
pub async fn fivem_badges(utc_offset: i64, app: AppHandle) -> HubResult<Vec<watch::Badge>> {
    blocking(move || {
        let state = super::state(&app);
        let samples = state.server.lock().map(|s| s.history.samples.clone()).unwrap_or_default();
        let now = bpz_core::now_secs();
        let crash_days = core_fivem::app_dir().map(|dir| {
            let (reports, _, _) = crash::scan(&dir, 3);
            let last = reports.iter().filter(|r| !r.title.contains("not a crash")).map(|r| r.when).max();
            let since = last.or_else(|| sessions(&state).first().map(|s| s.start)).unwrap_or(now);
            (now - since) / 86_400
        });
        Ok(watch::badges(&sessions(&state), &watch::comebacks(&samples), crash_days, now, utc_offset))
    })
    .await
}

#[tauri::command]
pub fn fivem_backups(state: State<'_, HubState>) -> Vec<mods::Backup> {
    mods::list_backups(&state.file("mod-backups"))
}

#[tauri::command]
pub async fn fivem_backup_now(app: AppHandle) -> HubResult<mods::Backup> {
    blocking(move || mods::backup(&app_dir()?, &super::state(&app).file("mod-backups"), 5)).await
}

#[tauri::command]
pub async fn fivem_backup_restore(id: String, app: AppHandle) -> HubResult<mods::Backup> {
    blocking(move || {
        ensure_closed()?;
        mods::restore_backup(&app_dir()?, &super::state(&app).file("mod-backups"), &id)
    })
    .await
}
