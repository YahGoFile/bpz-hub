//! "Max FPS for a game" on the Optimize page: pick a game, its settings go to
//! the fastest preset (textures left alone), with a backup and Undo.

use super::{HubResult, HubState};
use bpz_core::fivem::gta;
use bpz_core::games::fps::{self, Profile};
use bpz_core::{process, HubError};
use serde::Serialize;
use std::path::PathBuf;

const GTA_ID: &str = "gta";

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FpsGame {
    pub id: String,
    pub name: String,
    pub blurb: String,
    /// The game's settings file exists (it's created on first launch).
    pub found: bool,
    /// Already on Max FPS.
    pub applied: bool,
    pub has_backup: bool,
    /// The game is open right now.
    pub running: bool,
    /// Its id in the Games library, so "Boost and play" can start it.
    pub library_id: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FpsApplied {
    pub changed: usize,
    /// GTA/FiveM was open: applied the moment it closes.
    pub queued: bool,
}

fn backups(state: &HubState, id: &str) -> PathBuf {
    state.file("fps-backups").join(id)
}

fn running(p: &Profile, procs: &[String]) -> bool {
    procs.iter().any(|n| p.procs.contains(&n.as_str()))
}

fn library(state: &HubState) -> Vec<bpz_core::games::Game> {
    let cached = state.games.lock().ok().map(|g| g.clone()).unwrap_or_default();
    if cached.is_empty() {
        super::games::load_games(state)
    } else {
        cached
    }
}

#[tauri::command(async)]
pub fn fps_games(app: tauri::AppHandle) -> Vec<FpsGame> {
    let state = super::state(&app);
    let games = library(&state);
    let procs: Vec<String> = process::list(&mut sysinfo::System::new()).iter().map(|p| p.name.to_ascii_lowercase()).collect();
    let files = gta::settings_files();
    let max = gta::PRESETS.iter().find(|p| p.id == "max-fps");
    let mut out = vec![FpsGame {
        id: GTA_ID.into(),
        name: "GTA V and FiveM".into(),
        blurb: max.map(|p| p.blurb.to_string()).unwrap_or_default(),
        found: !files.is_empty(),
        applied: gta::detect_all(&files) == Some("max-fps"),
        has_backup: gta::has_backup(&files, &super::fivem::gta_backups(&state)),
        running: super::fivem::game_running(),
        library_id: games.iter().find(|g| g.name.to_ascii_lowercase().contains("grand theft auto")).map(|g| g.id.clone()),
    }];
    for p in fps::PROFILES {
        let path = fps::settings_path(p);
        out.push(FpsGame {
            id: p.id.into(),
            name: p.name.into(),
            blurb: p.blurb.into(),
            found: path.is_some(),
            applied: path.as_ref().and_then(|f| std::fs::read_to_string(f).ok()).is_some_and(|t| fps::is_applied(&t, p)),
            has_backup: fps::has_backup(&backups(&state, p.id)),
            running: running(p, &procs),
            library_id: games.iter().find(|g| fps::for_game(&g.name).is_some_and(|m| m.id == p.id)).map(|g| g.id.clone()),
        });
    }
    out
}

fn profile(id: &str) -> HubResult<&'static Profile> {
    fps::profile(id).ok_or_else(|| HubError::msg("Wain Hub doesn't have a preset for that game yet."))
}

#[tauri::command(async)]
pub fn fps_apply(id: String, app: tauri::AppHandle) -> HubResult<FpsApplied> {
    if id == GTA_ID {
        let done = super::fivem::fivem_gta_apply("max-fps".into(), app)?;
        return Ok(FpsApplied { changed: done.changed, queued: done.queued });
    }
    let state = super::state(&app);
    let p = profile(&id)?;
    let path = fps::settings_path(p).ok_or_else(|| HubError::msg(format!("Couldn't find {}'s settings. Start the game once so it creates them, then try again.", p.name)))?;
    let procs: Vec<String> = process::list(&mut sysinfo::System::new()).iter().map(|p| p.name.to_ascii_lowercase()).collect();
    if running(p, &procs) {
        return Err(HubError::msg(format!("Close {} first. It saves its own settings when it quits, which would undo this.", p.name)));
    }
    let changed = fps::apply(&path, &backups(&state, p.id), p)?;
    Ok(FpsApplied { changed, queued: false })
}

#[tauri::command(async)]
pub fn fps_restore(id: String, app: tauri::AppHandle) -> HubResult<()> {
    if id == GTA_ID {
        return super::fivem::fivem_gta_restore(app);
    }
    let state = super::state(&app);
    let p = profile(&id)?;
    let path = fps::settings_path(p).ok_or_else(|| HubError::msg(format!("Couldn't find {}'s settings.", p.name)))?;
    let procs: Vec<String> = process::list(&mut sysinfo::System::new()).iter().map(|p| p.name.to_ascii_lowercase()).collect();
    if running(p, &procs) {
        return Err(HubError::msg(format!("Close {} first.", p.name)));
    }
    fps::restore(&path, &backups(&state, p.id))
}

/// Boost and play: Max FPS, then start the game (FiveM for GTA).
#[tauri::command(async)]
pub fn fps_boost_play(id: String, app: tauri::AppHandle) -> HubResult<FpsApplied> {
    let state = super::state(&app);
    let done = fps_apply(id.clone(), app.clone())?;
    if id == GTA_ID {
        super::fivem::fivem_launch()?;
        return Ok(done);
    }
    let p = profile(&id)?;
    let game = library(&state).into_iter().find(|g| fps::for_game(&g.name).is_some_and(|m| m.id == p.id)).ok_or_else(|| HubError::msg(format!("Settings done. Couldn't find {} in your Games library to start it, so open it yourself.", p.name)))?;
    super::games::games_launch(game.id, app)?;
    Ok(done)
}

/// Turns game boost on or off. Off also takes back the graphics card choices Wain Hub made.
#[tauri::command(async)]
pub fn fps_set_boost(on: bool, app: tauri::AppHandle) -> HubResult<()> {
    let state = super::state(&app);
    let mut settings = state.settings();
    settings.game_boost = on;
    if !on {
        for exe in std::mem::take(&mut settings.gpu_prefs_set) {
            let _ = process::forget_gpu_preference(&exe);
        }
    }
    state.save_settings(settings)
}
