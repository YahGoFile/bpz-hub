use super::{blocking, HubResult, HubState};
use base64::Engine;
use bpz_core::games::pick::{self, Pick};
use bpz_core::games::profiles::{ActiveSession, GameProfile};
use bpz_core::games::{epic, sort, steam, CustomGame, Game, GameSession, PlayLog, Wrap};
use bpz_core::{json_store, process, HubError};
use std::path::{Path, PathBuf};
use tauri::{AppHandle, State};

/// Reads every launcher (Steam, Epic, added games). About 50-200 ms.
pub fn load_games(state: &HubState) -> Vec<Game> {
    let mut games = Vec::new();
    if let Some(root) = steam::find_root() {
        games.extend(steam::games(&root));
    }
    games.extend(epic::games(Path::new(epic::MANIFESTS)));
    games.extend(state.settings().custom_games.iter().map(CustomGame::to_game));
    let log: PlayLog = json_store::load(&state.file("playlog.json"));
    log.apply(&mut games);
    sort(&mut games);
    if let Ok(mut cache) = state.games.lock() {
        *cache = games.clone();
    }
    games
}

#[tauri::command]
pub async fn games_list(app: AppHandle) -> HubResult<Vec<Game>> {
    blocking(move || Ok(load_games(&super::state(&app)))).await
}

/// Cover art as a data URL. Only Steam's own image cache can be read.
#[tauri::command]
pub async fn games_cover(path: PathBuf) -> HubResult<String> {
    blocking(move || {
        let text = path.to_string_lossy().to_ascii_lowercase().replace('/', "\\");
        let image = text.ends_with(".jpg") || text.ends_with(".png");
        if !image || !text.contains("\\appcache\\librarycache\\") || text.contains("..") {
            return Err(HubError::msg("Not a cover image."));
        }
        let bytes = std::fs::read(&path).map_err(|e| HubError::io("Couldn't read the cover", e))?;
        let mime = if text.ends_with(".png") { "image/png" } else { "image/jpeg" };
        Ok(format!("data:{mime};base64,{}", base64::engine::general_purpose::STANDARD.encode(bytes)))
    })
    .await
}

fn find(state: &HubState, id: &str) -> HubResult<Game> {
    let cached = state.games.lock().ok().and_then(|g| g.iter().find(|g| g.id == id).cloned());
    cached.or_else(|| load_games(state).into_iter().find(|g| g.id == id)).ok_or_else(|| HubError::msg("That game isn't installed any more."))
}

#[tauri::command(async)]
pub fn games_launch(id: String, app: tauri::AppHandle) -> HubResult<()> {
    let state = crate::hub::state(&app);
    let game = find(&state, &id)?;
    process::open(&game.launch)
}

#[tauri::command(async)]
pub fn games_open_folder(id: String, app: tauri::AppHandle) -> HubResult<()> {
    let state = crate::hub::state(&app);
    let game = find(&state, &id)?;
    process::open(&game.install_dir.to_string_lossy())
}

#[tauri::command(async)]
pub fn games_add(exe: PathBuf, name: Option<String>, app: tauri::AppHandle) -> HubResult<()> {
    let state = crate::hub::state(&app);
    if !exe.to_string_lossy().to_ascii_lowercase().ends_with(".exe") || !exe.is_file() {
        return Err(HubError::msg("Pick the game's .exe file."));
    }
    let name = name.filter(|n| !n.trim().is_empty()).unwrap_or_else(|| exe.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default());
    let mut settings = state.settings();
    if settings.custom_games.iter().any(|g| g.exe == exe) {
        return Ok(());
    }
    settings.custom_games.push(CustomGame { name, exe });
    state.save_settings(settings)
}

#[tauri::command]
pub fn games_remove(id: String, state: State<'_, HubState>) -> HubResult<()> {
    let mut settings = state.settings();
    settings.custom_games.retain(|g| g.to_game().id != id);
    state.save_settings(settings)
}

#[tauri::command]
pub fn games_pick(crew_on: usize, seed: u64, state: State<'_, HubState>) -> Option<Pick> {
    let games = state.games.lock().map(|g| g.clone()).unwrap_or_default();
    pick::pick(&games, bpz_core::now_secs(), crew_on, seed)
}

#[tauri::command]
pub fn games_set_profile(id: String, profile: GameProfile, state: State<'_, HubState>) -> HubResult<()> {
    let mut settings = state.settings();
    settings.profiles.games.insert(id, profile);
    state.save_settings(settings)
}

#[tauri::command]
pub fn games_active(state: State<'_, HubState>) -> Option<ActiveSession> {
    state.session.lock().ok().and_then(|s| s.clone())
}

#[tauri::command]
pub fn games_wrap(utc_offset: i64, state: State<'_, HubState>) -> Wrap {
    let games: Vec<GameSession> = json_store::load(&state.file("game-sessions.json"));
    bpz_core::games::wrap(&games, &super::fivem::sessions(&state), bpz_core::now_secs(), utc_offset)
}

/// Saves the weekly wrap picture where Ray chose (from the save dialog).
#[tauri::command(async)]
pub fn games_save_png(path: PathBuf, data: String) -> HubResult<()> {
    if !path.to_string_lossy().to_ascii_lowercase().ends_with(".png") {
        return Err(HubError::msg("Save it as a .png file."));
    }
    let b64 = data.split_once(',').map(|(_, b)| b).unwrap_or(&data);
    let bytes = base64::engine::general_purpose::STANDARD.decode(b64).map_err(|_| HubError::msg("The picture didn't come through."))?;
    std::fs::write(&path, bytes).map_err(|e| HubError::io("Couldn't save the picture", e))
}
