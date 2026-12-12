//! Everything beyond Space Finder: Games, FiveM, PC Stats, Network, Audio,
//! Optimize extras and Get race-ready. Logic lives in `bpz-core`; this layer
//! holds state, settings and the background watcher.

pub mod apps;
pub mod audio;
pub mod fivem;
pub mod fps;
pub mod games;
pub mod net;
pub mod optimize;
pub mod race;
pub mod shell;
pub mod stats;
pub mod watcher;

use bpz_core::audio::smart_mix::{SmartMix, SmartMixConfig};
use bpz_core::fivem::server::ServerStatus;
use bpz_core::fivem::watch::ServerHistory;
use bpz_core::games::profiles::{ActiveSession, Profiles};
use bpz_core::games::{CustomGame, Game};
use bpz_core::net::ping::Target;
use bpz_core::stats::bottleneck::Sample;
use bpz_core::stats::Monitor;
use bpz_core::{json_store, HubError};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, VecDeque};
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, Manager};

pub type HubResult<T> = Result<T, HubError>;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SavedServer {
    /// Join code or "host:port".
    pub id: String,
    pub name: String,
}

/// Weekly clean-up of safe Quick wins, only when the PC is idle.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AutoClean {
    pub enabled: bool,
    pub every_days: u32,
    pub last_run: i64,
}

impl Default for AutoClean {
    fn default() -> Self {
        AutoClean { enabled: false, every_days: 7, last_run: 0 }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Alerts {
    pub server_online: bool,
    pub crew: bool,
    pub ping_spike: bool,
    pub temps: bool,
}

impl Default for Alerts {
    fn default() -> Self {
        Alerts { server_online: true, crew: true, ping_spike: true, temps: true }
    }
}

/// Saved in settings.json in Wain Hub's data folder.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct HubSettings {
    /// The pinned server: a cfx.re join code or "host:port".
    pub server_code: Option<String>,
    /// Its real name, as the server reports it (shown while it's offline).
    pub server_name: Option<String>,
    /// Every server Ray has added, so he can switch between them.
    pub servers: Vec<SavedServer>,
    pub crew: Vec<String>,
    /// Join the moment the server comes back after a restart.
    pub auto_join: bool,
    pub ping_targets: Vec<Target>,
    pub smart_mix: SmartMixConfig,
    pub profiles: Profiles,
    pub custom_games: Vec<CustomGame>,
    /// Apps Get race-ready closes (it asks first).
    pub race_ready_close: Vec<String>,
    pub alerts: Alerts,
    pub auto_clean: AutoClean,
    /// The close button hides to the tray (Quit is in the tray menu).
    pub close_to_tray: bool,
    /// Nudge after this many minutes of non-stop play (0 = off).
    pub break_reminder_mins: u32,
    /// GTA preset to keep: put back after GTA/FiveM closes if anything changed it.
    pub gta_keep: Option<String>,
    /// Game boost: while a game runs it gets High priority and the fast graphics card.
    pub game_boost: bool,
    /// Games Wain Hub set to the fast graphics card (so turning boost off takes only those back).
    pub gpu_prefs_set: Vec<String>,
}

impl Default for HubSettings {
    fn default() -> Self {
        HubSettings {
            server_code: None,
            server_name: None,
            servers: Vec::new(),
            crew: Vec::new(),
            auto_join: false,
            ping_targets: vec![
                Target { name: "Cloudflare (Sydney or nearest)".into(), address: "1.1.1.1:443".into() },
                Target { name: "Google".into(), address: "8.8.8.8:443".into() },
            ],
            smart_mix: SmartMixConfig::default(),
            profiles: Profiles::default(),
            custom_games: Vec::new(),
            race_ready_close: vec!["chrome.exe".into(), "msedge.exe".into(), "EpicGamesLauncher.exe".into()],
            alerts: Alerts::default(),
            auto_clean: AutoClean::default(),
            close_to_tray: true,
            break_reminder_mins: 0,
            gta_keep: None,
            game_boost: true,
            gpu_prefs_set: Vec::new(),
        }
    }
}

#[derive(Default)]
pub struct ServerLive {
    pub status: Option<ServerStatus>,
    pub error: Option<String>,
    pub history: ServerHistory,
    pub crew_online: Vec<String>,
    pub last_fetch: i64,
}

/// address -> (time, ms or None if lost), last hour.
pub type PingLog = HashMap<String, VecDeque<(i64, Option<f64>)>>;

/// Shared state for all hub features.
pub struct HubState {
    pub data: PathBuf,
    pub settings: Mutex<HubSettings>,
    pub monitor: Mutex<Monitor>,
    /// Last 10 minutes of samples (every 2 s) for graphs and the bottleneck detector.
    pub samples: Mutex<VecDeque<(i64, Sample)>>,
    pub server: Mutex<ServerLive>,
    /// address -> last hour of pings (every 30 s)
    pub pings: Mutex<PingLog>,
    pub session: Mutex<Option<ActiveSession>>,
    pub games: Mutex<Vec<Game>>,
    #[cfg_attr(not(windows), allow(dead_code))]
    pub smart_mix: Mutex<SmartMix>,
    pub speed_cancel: AtomicBool,
    /// One winget job at a time.
    pub installing: AtomicBool,
    /// winget list, cached for a minute (it takes a few seconds).
    pub installed_cache: Mutex<Option<(i64, Vec<bpz_core::apps::winget::Package>)>>,
    pub trace_running: AtomicBool,
    /// pid -> program name, refreshed every 5 s (the Audio page asks twice a second).
    pub proc_names: Mutex<(i64, HashMap<u32, String>)>,
    /// Ids of games running now ("fivem" for FiveM), for the overlay.
    pub running: Mutex<Vec<String>>,
    /// "Tell me when there's a slot": on until a slot opens or it's turned off.
    pub slot_watch: AtomicBool,
    /// GTA preset picked while the game was open: applied once it closes.
    pub gta_pending: Mutex<Option<String>>,
}

impl HubState {
    pub fn new(data: PathBuf) -> Self {
        let server = ServerLive { history: json_store::load(&data.join("server-history.json")), ..Default::default() };
        HubState {
            settings: Mutex::new({
                let mut s: HubSettings = json_store::load(&data.join("settings.json"));
                // Older settings had one server and no list.
                if let (Some(id), true) = (s.server_code.clone(), s.servers.is_empty()) {
                    s.servers.push(SavedServer { name: s.server_name.clone().unwrap_or_else(|| id.clone()), id });
                }
                s
            }),
            data,
            monitor: Mutex::new(Monitor::default()),
            samples: Mutex::new(VecDeque::new()),
            server: Mutex::new(server),
            pings: Mutex::new(HashMap::new()),
            session: Mutex::new(None),
            games: Mutex::new(Vec::new()),
            smart_mix: Mutex::new(SmartMix::default()),
            speed_cancel: AtomicBool::new(false),
            installing: AtomicBool::new(false),
            installed_cache: Mutex::new(None),
            trace_running: AtomicBool::new(false),
            proc_names: Mutex::new((0, HashMap::new())),
            running: Mutex::new(Vec::new()),
            slot_watch: AtomicBool::new(false),
            gta_pending: Mutex::new(None),
        }
    }

    pub fn file(&self, name: &str) -> PathBuf {
        self.data.join(name)
    }

    pub fn settings(&self) -> HubSettings {
        self.settings.lock().map(|s| s.clone()).unwrap_or_default()
    }

    pub fn save_settings(&self, settings: HubSettings) -> HubResult<()> {
        json_store::save(&self.file("settings.json"), &settings)?;
        if let Ok(mut s) = self.settings.lock() {
            *s = settings;
        }
        Ok(())
    }
}

/// A toast the app shows (server back online, crew joined, ping spike...).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HubEvent {
    pub kind: String,
    pub tone: String,
    pub title: String,
    pub body: Option<String>,
}

pub fn notify(app: &AppHandle, kind: &str, tone: &str, title: impl Into<String>, body: Option<String>) {
    let _ = app.emit("hub-event", HubEvent { kind: kind.into(), tone: tone.into(), title: title.into(), body });
}

pub fn state(app: &AppHandle) -> tauri::State<'_, HubState> {
    app.state::<HubState>()
}

pub async fn blocking<T: Send + 'static>(job: impl FnOnce() -> HubResult<T> + Send + 'static) -> HubResult<T> {
    tauri::async_runtime::spawn_blocking(job).await.map_err(|e| HubError::msg(format!("Background job failed: {e}")))?
}

#[tauri::command]
pub fn hub_settings(state: tauri::State<'_, HubState>) -> HubSettings {
    state.settings()
}

#[tauri::command]
pub fn hub_save_settings(settings: HubSettings, state: tauri::State<'_, HubState>) -> HubResult<()> {
    state.save_settings(settings)
}
