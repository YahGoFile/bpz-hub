//! Background watcher (one thread, wakes every 2 s; Smart Mix has its own
//! 250 ms thread on Windows). Light by design: processes every 6 s, the
//! server every 30 s (every 5 s while it's down), pings every 30 s.

use super::{notify, HubState};
use bpz_core::fivem::watch::{self, Observation, ServerEvent, Session};
use bpz_core::games::{GameSession, PlayLog};
use bpz_core::net::ping;
use bpz_core::{fivem, json_store, now_secs, process};
use std::collections::{HashMap, VecDeque};
use std::sync::atomic::Ordering;
use std::time::Duration;
use tauri::{AppHandle, Emitter};

const TICK: Duration = Duration::from_secs(2);

#[derive(Default)]
struct Memory {
    tick: u64,
    games_running: HashMap<String, i64>,
    fivem_started: Option<i64>,
    race_game_seen: bool,
    last_temp_alert: i64,
    last_spike_alert: HashMap<String, i64>,
    next_server_poll: i64,
    last_break_nudge: i64,
    /// Game processes already raised (or that refused), by pid.
    boosted: std::collections::HashSet<u32>,
}

pub fn start(app: AppHandle) {
    let main = app.clone();
    std::thread::Builder::new()
        .name("bpz-watcher".into())
        .spawn(move || {
            let mut memory = Memory::default();
            let mut sys = sysinfo::System::new();
            loop {
                let state = super::state(&main);
                sample(&main, &state, &mut memory);
                if memory.tick.is_multiple_of(3) {
                    let procs = process::list(&mut sys);
                    games(&main, &state, &mut memory, &procs);
                    fivem_sessions(&main, &state, &mut memory, &procs);
                    game_boost(&state, &mut memory, &procs, physical_cores());
                    publish_running(&main, &state, &memory);
                    break_reminder(&main, &state, &mut memory);
                }
                if now_secs() >= memory.next_server_poll {
                    server(&main, &state, &mut memory);
                }
                if memory.tick % 15 == 7 {
                    pings(&main, &state, &mut memory);
                }
                if memory.tick % 1800 == 900 {
                    auto_clean(&main, &state, &memory);
                }
                memory.tick += 1;
                std::thread::sleep(TICK);
            }
        })
        .ok();
    #[cfg(windows)]
    std::thread::Builder::new().name("bpz-smart-mix".into()).spawn(move || smart_mix(app)).ok();
}

fn sample(app: &AppHandle, state: &HubState, memory: &mut Memory) {
    let Ok(mut monitor) = state.monitor.lock() else { return };
    let snap = monitor.snapshot(false);
    drop(monitor);
    let s = super::stats::sample_of(&snap);
    if let Ok(mut samples) = state.samples.lock() {
        samples.push_back((snap.at, s));
        while samples.len() > 300 {
            samples.pop_front();
        }
    }
    let hot_gpu = s.gpu_temp.filter(|t| *t >= 88.0);
    let hot_cpu = s.cpu_temp.filter(|t| *t >= 95.0);
    if (hot_gpu.is_some() || hot_cpu.is_some()) && snap.at - memory.last_temp_alert > 600 && state.settings().alerts.temps {
        memory.last_temp_alert = snap.at;
        let what = match (hot_gpu, hot_cpu) {
            (Some(g), _) => format!("Graphics card at {g:.0} °C"),
            (_, Some(c)) => format!("Processor at {c:.0} °C"),
            _ => String::new(),
        };
        notify(app, "temp", "warn", what, Some("It may slow itself down. PC Stats shows what to do.".into()));
    }
}

fn games(app: &AppHandle, state: &HubState, memory: &mut Memory, procs: &[process::ProcInfo]) {
    if memory.tick.is_multiple_of(150) || (state.games.lock().map(|g| g.is_empty()).unwrap_or(true) && memory.tick.is_multiple_of(30)) {
        super::games::load_games(state);
    }
    let games = state.games.lock().map(|g| g.clone()).unwrap_or_default();
    let settings = state.settings();
    let now = now_secs();
    for game in &games {
        if game.install_dir.as_os_str().len() < 4 {
            continue;
        }
        let running = process::running_from(procs, &game.install_dir).is_some();
        let started = memory.games_running.get(&game.id).copied();
        match (running, started) {
            (true, None) => {
                memory.games_running.insert(game.id.clone(), now);
                let profile = settings.profiles.games.get(&game.id).filter(|p| p.enabled);
                let busy = state.session.lock().map(|s| s.is_some()).unwrap_or(true);
                if let (Some(profile), false) = (profile, busy) {
                    let session = super::race::apply(state, &game.id, &game.name, profile, procs);
                    if let Ok(mut s) = state.session.lock() {
                        *s = Some(session);
                    }
                    notify(app, "profile", "good", format!("{} profile on", game.name), Some("Everything goes back when the game closes.".into()));
                }
            }
            (false, Some(start)) => {
                memory.games_running.remove(&game.id);
                let mut log: PlayLog = json_store::load(&state.file("playlog.json"));
                log.add(&game.id, now, ((now - start) / 60).max(0) as u64);
                let _ = json_store::save(&state.file("playlog.json"), &log);
                if now - start >= 60 {
                    let path = state.file("game-sessions.json");
                    let mut sessions: Vec<GameSession> = json_store::load(&path);
                    sessions.push(GameSession { game_id: game.id.clone(), name: game.name.clone(), start, end: now });
                    let keep = sessions.len().saturating_sub(1000);
                    sessions.drain(..keep);
                    let _ = json_store::save(&path, &sessions);
                }
                let session = state.session.lock().ok().and_then(|mut s| if s.as_ref().is_some_and(|x| x.game_id == game.id) { s.take() } else { None });
                if let Some(session) = session {
                    let undone = super::race::undo(state, &session);
                    notify(app, "profile", "info", format!("{} closed, PC set back", game.name), (!undone.is_empty()).then(|| undone.join(", ")));
                }
            }
            _ => {}
        }
    }
}

/// Game boost: the game itself (never anything else) gets High priority, or
/// Above normal on small CPUs, plus the fast graphics card. Priority ends by
/// itself when the game closes.
fn game_boost(state: &HubState, memory: &mut Memory, procs: &[process::ProcInfo], cores: usize) {
    let alive: std::collections::HashSet<u32> = procs.iter().map(|p| p.pid).collect();
    memory.boosted.retain(|pid| alive.contains(pid));
    let settings = state.settings();
    if !settings.game_boost {
        return;
    }
    let games = state.games.lock().map(|g| g.clone()).unwrap_or_default();
    let mut targets: Vec<&process::ProcInfo> = Vec::new();
    for game in games.iter().filter(|g| memory.games_running.contains_key(&g.id)) {
        targets.extend(process::game_processes(procs, Some(&game.install_dir), &[]));
    }
    let named: Vec<&str> = bpz_core::games::fps::PROFILES.iter().flat_map(|p| p.procs.iter().copied()).filter(|n| !n.contains("launcher") && *n != "javaw.exe").collect();
    targets.extend(process::game_processes(procs, None, &named));
    targets.extend(procs.iter().filter(|p| fivem::is_game_process(&p.name)));
    let boost = process::boost_for(cores.max(1));
    let mut new_gpu = Vec::new();
    for p in targets {
        if !memory.boosted.insert(p.pid) {
            continue;
        }
        let _ = process::raise_priority(p.pid, boost);
        if let Some(exe) = &p.exe {
            let key = exe.to_string_lossy().to_string();
            if !settings.gpu_prefs_set.contains(&key) && process::prefer_fast_gpu(exe).unwrap_or(false) {
                new_gpu.push(key);
            }
        }
    }
    if !new_gpu.is_empty() {
        let mut s = state.settings();
        s.gpu_prefs_set.extend(new_gpu);
        let _ = state.save_settings(s);
    }
}

fn fivem_sessions(app: &AppHandle, state: &HubState, memory: &mut Memory, procs: &[process::ProcInfo]) {
    let game_on = procs.iter().any(|p| fivem::is_game_process(&p.name));
    let now = now_secs();
    match (game_on, memory.fivem_started) {
        (true, None) => {
            memory.fivem_started = Some(now);
            memory.race_game_seen = true;
        }
        (false, Some(start)) => {
            memory.fivem_started = None;
            if now - start >= 60 {
                let path = state.file("fivem-sessions.json");
                let mut sessions: Vec<Session> = json_store::load(&path);
                sessions.push(Session { start, end: now });
                let keep = sessions.len().saturating_sub(500);
                sessions.drain(..keep);
                let _ = json_store::save(&path, &sessions);
            }
        }
        _ => {}
    }
    // "Keep this GTA preset": checked every 30 s while GTA/FiveM is closed
    // (GTA only reads settings.xml at start, and rewrites it on exit).
    let preset_name = |id: &str| fivem::gta::PRESETS.iter().find(|p| p.id == id).map(|p| p.name).unwrap_or("Your");
    // A preset picked while the game was open goes on as soon as it closes
    // (a few seconds' grace so GTA has finished writing its own copy).
    if !game_on && memory.tick.is_multiple_of(3) {
        let pending = state.gta_pending.lock().ok().and_then(|p| p.clone());
        if let Some(id) = pending {
            // Files busy or missing: tried again in a few seconds.
            if fivem::gta::apply_all(&fivem::gta::settings_files(), &super::fivem::gta_backups(state), &id).is_ok() {
                if let Ok(mut p) = state.gta_pending.lock() {
                    *p = None;
                }
                notify(app, "gta", "good", format!("{} graphics applied", preset_name(&id)), Some("Ready for when you next start FiveM.".into()));
            }
        }
    }
    if !game_on && memory.tick % 15 == 3 {
        if let Some(id) = state.settings().gta_keep {
            if let Ok(fixed) = fivem::gta::keep_all(&fivem::gta::settings_files(), &super::fivem::gta_backups(state), &id) {
                if fixed > 0 {
                    notify(app, "gta", "info", format!("{} graphics put back", preset_name(&id)), Some(format!("{fixed} settings had changed. Ready for next time.")));
                }
            }
        }
    }
    // Get race-ready is undone once GTA has run and closed again.
    if !game_on && memory.race_game_seen {
        memory.race_game_seen = false;
        let session = state.session.lock().ok().and_then(|mut s| if s.as_ref().is_some_and(|x| x.game_id == "fivem") { s.take() } else { None });
        if let Some(session) = session {
            let undone = super::race::undo(state, &session);
            notify(app, "race", "info", "FiveM closed, PC set back", (!undone.is_empty()).then(|| undone.join(", ")));
        }
    }
}

/// Tells the overlay which games are open (only when that changes).
fn publish_running(app: &AppHandle, state: &HubState, memory: &Memory) {
    let mut now: Vec<String> = memory.games_running.keys().cloned().collect();
    if memory.fivem_started.is_some() {
        now.push("fivem".into());
    }
    now.sort();
    let Ok(mut running) = state.running.lock() else { return };
    if *running != now {
        *running = now.clone();
        drop(running);
        let _ = app.emit("games-running", now);
    }
}

fn server(app: &AppHandle, state: &HubState, memory: &mut Memory) {
    let settings = state.settings();
    let now = now_secs();
    if settings.server_code.is_none() {
        memory.next_server_poll = now + 30;
        return;
    }
    let before_crew = state.server.lock().map(|s| s.crew_online.clone()).unwrap_or_default();
    let result = super::fivem::refresh(state);
    let Ok(mut live) = state.server.lock() else { return };
    let (online, players, max_players) = match &result {
        Ok(s) => (s.online, s.players, s.max_players),
        Err(_) => {
            // The list itself was unreachable: try again soon, record nothing.
            memory.next_server_poll = now + 30;
            return;
        }
    };
    let event = live.history.record(Observation { at: now, online, players });
    let _ = json_store::save(&state.file("server-history.json"), &live.history);
    let name = settings.server_name.clone().unwrap_or("Your server".into());
    let crew_now = live.crew_online.clone();
    drop(live);
    match event {
        Some(ServerEvent::WentDown) => notify(app, "server", "warn", format!("{name} went down"), Some(if settings.auto_join { "Restart watch is on: you'll be joined when it's back.".into() } else { "Restart watch will tell you when it's back.".into() })),
        Some(ServerEvent::CameBack { down_secs }) => {
            if settings.alerts.server_online {
                notify(app, "server", "good", format!("{name} is back online"), Some(format!("Down for {} min. Be first in!", (down_secs / 60).max(1))));
            }
            let game_open = process::list(&mut sysinfo::System::new()).iter().any(|p| fivem::is_game_process(&p.name));
            if settings.auto_join && !game_open {
                if let Ok(url) = super::fivem::connect_url(state) {
                    let _ = process::open_via_explorer(&url);
                }
            }
        }
        None => {}
    }
    if settings.alerts.crew {
        for joined in watch::newly_joined(&before_crew, &crew_now) {
            notify(app, "crew", "good", format!("{joined} just joined {name}"), None);
        }
    }
    let watching = state.slot_watch.load(Ordering::Relaxed);
    if watching && watch::slot_open(online, players, max_players) {
        state.slot_watch.store(false, Ordering::Relaxed);
        notify(app, "slot", "good", format!("A slot just opened on {name}"), Some(format!("{players}/{max_players} players. Get in quick!")));
        let game_open = process::list(&mut sysinfo::System::new()).iter().any(|p| fivem::is_game_process(&p.name));
        if settings.auto_join && !game_open {
            if let Ok(url) = super::fivem::connect_url(state) {
                let _ = process::open_via_explorer(&url);
            }
        }
    }
    // Faster checks while it's down or while waiting for a slot.
    memory.next_server_poll = now + if !online { 5 } else if state.slot_watch.load(Ordering::Relaxed) { 10 } else { 30 };
}

/// "You've been playing 2 hours": once per interval while a game keeps running.
fn break_reminder(app: &AppHandle, state: &HubState, memory: &mut Memory) {
    let mins = state.settings().break_reminder_mins as i64;
    let started = memory.fivem_started.into_iter().chain(memory.games_running.values().copied()).min();
    let (Some(start), true) = (started, mins > 0) else {
        memory.last_break_nudge = 0;
        return;
    };
    let now = now_secs();
    let since = if memory.last_break_nudge > start { memory.last_break_nudge } else { start };
    if now - since >= mins * 60 {
        memory.last_break_nudge = now;
        let played = (now - start) / 60;
        notify(app, "break", "info", format!("You've been playing {} h {} min", played / 60, played % 60), Some("Good moment to stretch, drink some water and rest your eyes.".into()));
    }
}

/// Weekly clean, only when nothing's being played and the CPU is quiet.
fn auto_clean(app: &AppHandle, state: &HubState, memory: &Memory) {
    let mut settings = state.settings();
    let now = now_secs();
    if !settings.auto_clean.enabled || now - settings.auto_clean.last_run < settings.auto_clean.every_days.max(1) as i64 * 86_400 {
        return;
    }
    let busy = memory.fivem_started.is_some() || !memory.games_running.is_empty();
    let cpu: Vec<f32> = state.samples.lock().map(|s| s.iter().rev().take(60).map(|(_, x)| x.cpu).collect()).unwrap_or_default();
    let quiet = !cpu.is_empty() && cpu.iter().sum::<f32>() / (cpu.len() as f32) < 20.0;
    if busy || !quiet {
        return;
    }
    let paths = tauri::Manager::state::<crate::paths::AppPaths>(app);
    if let Ok(bytes) = crate::space_finder::commands::auto_clean(&paths) {
        settings.auto_clean.last_run = now;
        let _ = state.save_settings(settings);
        if bytes > 0 {
            notify(app, "clean", "good", format!("Weekly clean freed {:.1} GB", bytes as f64 / 1e9), Some("Safe caches and temp files only. Undo in Optimize, Undo history.".into()));
        }
    }
}

fn pings(app: &AppHandle, state: &HubState, memory: &mut Memory) {
    let targets = super::net::targets(state);
    let now = now_secs();
    let gaming = memory.fivem_started.is_some() || !memory.games_running.is_empty();
    for target in targets {
        let result = ping::tcp_ping(&target.address, Duration::from_secs(2));
        let Ok(mut all) = state.pings.lock() else { return };
        let history = all.entry(target.address.clone()).or_insert_with(VecDeque::new);
        let recent: Vec<f64> = history.iter().rev().take(20).filter_map(|(_, p)| *p).collect();
        let spike = ping::is_spike(&recent, result);
        history.push_back((now, result));
        while history.len() > 120 {
            history.pop_front();
        }
        drop(all);
        let last = memory.last_spike_alert.get(&target.address).copied().unwrap_or(0);
        if spike && gaming && now - last > 300 && state.settings().alerts.ping_spike {
            memory.last_spike_alert.insert(target.address.clone(), now);
            let body = match result {
                Some(ms) => format!("{ms:.0} ms (normally about {:.0} ms).", recent.iter().sum::<f64>() / recent.len().max(1) as f64),
                None => "No answer. Network page has the lag finder.".into(),
            };
            notify(app, "ping", "warn", format!("Ping spike to {}", target.name), Some(body));
        }
    }
}

#[cfg(windows)]
fn smart_mix(app: AppHandle) {
    use bpz_core::audio;
    let start = std::time::Instant::now();
    let mut names: HashMap<u32, String> = HashMap::new();
    let mut sys = sysinfo::System::new();
    let mut last_names = 0u64;
    loop {
        let state = super::state(&app);
        let config = state.settings().smart_mix;
        let now_ms = start.elapsed().as_millis() as u64;
        if !config.enabled {
            let restore = state.smart_mix.lock().map(|mut m| m.release_all()).unwrap_or_default();
            for (pid, volume) in restore {
                let _ = audio::set_app_volume(pid, volume);
            }
            std::thread::sleep(Duration::from_secs(1));
            continue;
        }
        if now_ms - last_names > 5000 || names.is_empty() {
            names = process::list(&mut sys).into_iter().map(|p| (p.pid, p.name)).collect();
            last_names = now_ms;
        }
        if let Ok(sessions) = audio::sessions() {
            let live: Vec<(u32, &str, f32, f32)> = sessions.iter().map(|s| (s.pid, names.get(&s.pid).map(String::as_str).unwrap_or(""), s.peak, s.volume)).collect();
            let changes = state.smart_mix.lock().map(|mut m| m.step(&config, &live, now_ms)).unwrap_or_default();
            for (pid, volume) in changes {
                let _ = audio::set_app_volume(pid, volume);
            }
        }
        std::thread::sleep(Duration::from_millis(250));
    }
}

/// Real CPU cores (not threads), for how far game boost goes.
fn physical_cores() -> usize {
    sysinfo::System::physical_core_count().unwrap_or_else(|| std::thread::available_parallelism().map(|n| n.get() / 2).unwrap_or(4))
}
