import { call, channel, isTauri } from "../../lib/tauri";
import { createHubMock } from "./mock";
import type * as T from "./types";

/** Everything the hub screens ask the backend for. */
export interface HubApi {
  settings(): Promise<T.HubSettings>;
  saveSettings(settings: T.HubSettings): Promise<void>;

  games(): Promise<T.Game[]>;
  cover(path: string): Promise<string>;
  launch(id: string): Promise<void>;
  openFolder(id: string): Promise<void>;
  addGame(exe: string, name: string | null): Promise<void>;
  removeGame(id: string): Promise<void>;
  pick(crewOn: number, seed: number): Promise<T.Pick | null>;
  setProfile(id: string, profile: T.GameProfile): Promise<void>;
  activeSession(): Promise<T.ActiveSession | null>;

  raceCheck(): Promise<T.Check[]>;
  raceGo(): Promise<T.ActiveSession>;
  raceUndo(): Promise<string[]>;

  fivem(utcOffset: number): Promise<T.FivemOverview>;
  fivemRefresh(): Promise<T.ServerStatus>;
  fivemSetServer(input: string): Promise<T.ServerStatus>;
  fivemLookup(input: string): Promise<T.ServerStatus>;
  fivemPin(id: string): Promise<void>;
  fivemForget(id: string): Promise<void>;
  fivemJoin(): Promise<void>;
  fpsGames(): Promise<T.FpsGame[]>;
  fpsApply(id: string): Promise<T.FpsApplied>;
  fpsRestore(id: string): Promise<void>;
  /** Max FPS, then start the game. */
  fpsBoostPlay(id: string): Promise<T.FpsApplied>;
  /** Game boost on/off (off also takes back the graphics card choices). */
  fpsSetBoost(on: boolean): Promise<void>;
  /** Press play on a saved server: makes it the main one and joins it. */
  fivemPlay(id: string): Promise<void>;
  /** Quick status for every saved server. */
  fivemServers(): Promise<T.ServerRow[]>;
  fivemLaunch(): Promise<void>;
  mods(): Promise<T.ModsOverview>;
  modToggle(id: string, enabled: boolean): Promise<void>;
  modSetSave(name: string, ids: string[]): Promise<T.ModSets>;
  modSetDelete(name: string): Promise<T.ModSets>;
  modSetApply(name: string): Promise<string[]>;
  modsRestore(ids: string[]): Promise<void>;
  crashes(): Promise<T.Crashes>;
  fixPlan(): Promise<string[]>;
  fixClose(): Promise<number>;
  gta(): Promise<T.GtaOverview>;
  gtaApply(preset: string): Promise<T.GtaApplied>;
  gtaRestore(): Promise<void>;
  /** Keep a preset in place after GTA/FiveM closes (null = stop). */
  gtaKeep(preset: string | null): Promise<void>;

  stats(): Promise<T.StatsSnapshot>;
  statsHistory(): Promise<T.StatsPoint[]>;
  bottleneck(): Promise<T.Verdict[]>;
  gpuCards(): Promise<T.GpuCard[]>;
  endProcess(pid: number, name: string, force: boolean): Promise<void>;

  connection(): Promise<T.Connection>;
  speedTest(onProgress: (p: T.SpeedProgress) => void): Promise<T.SpeedResult>;
  cancelSpeed(): Promise<void>;
  speedHistory(): Promise<T.SpeedResult[]>;
  pings(): Promise<T.TargetStatus[]>;
  setTargets(targets: T.Target[]): Promise<void>;
  trace(host: string, onHop: (h: T.Hop) => void): Promise<T.TraceResult>;

  audioDevices(): Promise<T.AudioDevice[]>;
  setDeviceVolume(id: string, volume: number): Promise<void>;
  setDeviceMute(id: string, muted: boolean): Promise<void>;
  audioApps(): Promise<T.AppAudio[]>;
  setAppVolume(pid: number, volume: number): Promise<void>;
  setAppMute(pid: number, muted: boolean): Promise<void>;
  micStatus(): Promise<T.MicSetup>;
  micApply(micName: string, remove: boolean): Promise<void>;
  audioOpen(target: "sound-settings" | "apo-download" | "vbcable-download" | "apo-configurator" | "app-installer" | "nvidia-app"): Promise<void>;

  catalog(): Promise<T.Catalog>;
  searchApps(query: string): Promise<T.Package[]>;
  installedApps(fresh: boolean): Promise<T.Package[]>;
  appUpdates(): Promise<T.Package[]>;
  runApp(action: "install" | "upgrade" | "uninstall", id: string, onProgress: (p: T.InstallProgress) => void): Promise<string>;
  installFile(path: string): Promise<void>;

  tweaks(): Promise<T.TweakState[]>;
  setTweak(id: string, on: boolean): Promise<void>;
  dns(): Promise<T.DnsOverview>;
  dnsBench(servers: string[]): Promise<T.DnsBench[]>;
  setDns(adapter: string, servers: string): Promise<void>;

  heatmap(utcOffset: number): Promise<T.Heatmap>;
  badges(utcOffset: number): Promise<T.Badge[]>;
  modBackups(): Promise<T.ModBackup[]>;
  backupMods(): Promise<T.ModBackup>;
  restoreMods(id: string): Promise<T.ModBackup>;
  wrap(utcOffset: number): Promise<T.Wrap>;
  savePng(path: string, data: string): Promise<void>;

  overlayShow(visible: boolean): Promise<void>;
  autostart(): Promise<{ enabled: boolean }>;
  setAutostart(enabled: boolean): Promise<void>;
  quit(): Promise<void>;
  /** Game ids running now ("fivem" for FiveM). */
  gamesRunning(): Promise<string[]>;
  /** Save everything to one file; `window` is this window's own settings. */
  backup(path: string, window: string): Promise<void>;
  /** Restore a backup; returns the window's settings to save. */
  restore(path: string): Promise<string>;
  slotWatch(on: boolean): Promise<boolean>;
  slotWatching(): Promise<boolean>;

  startupApps(): Promise<T.StartupApp[]>;
  setStartup(id: string, enabled: boolean): Promise<void>;
  powerPlans(): Promise<T.PowerPlan[]>;
  setPower(guid: string): Promise<void>;
  addUltimate(): Promise<T.PowerPlan[]>;
}

const tauriHub: HubApi = {
  settings: () => call("hub_settings"),
  saveSettings: (settings) => call("hub_save_settings", { settings }),

  games: () => call("games_list"),
  cover: (path) => call("games_cover", { path }),
  launch: (id) => call("games_launch", { id }),
  openFolder: (id) => call("games_open_folder", { id }),
  addGame: (exe, name) => call("games_add", { exe, name }),
  removeGame: (id) => call("games_remove", { id }),
  pick: (crewOn, seed) => call("games_pick", { crewOn, seed }),
  setProfile: (id, profile) => call("games_set_profile", { id, profile }),
  activeSession: () => call("games_active"),

  raceCheck: () => call("race_check"),
  raceGo: () => call("race_go"),
  raceUndo: () => call("race_undo"),

  fivem: (utcOffset) => call("fivem_overview", { utcOffset }),
  fivemRefresh: () => call("fivem_refresh"),
  fivemSetServer: (input) => call("fivem_set_server", { input }),
  fivemLookup: (input) => call("fivem_lookup", { input }),
  fivemPin: (id) => call("fivem_pin", { id }),
  fivemForget: (id) => call("fivem_forget_server", { id }),
  fivemJoin: () => call("fivem_join"),
  fpsGames: () => call("fps_games"),
  fpsApply: (id) => call("fps_apply", { id }),
  fpsRestore: (id) => call("fps_restore", { id }),
  fpsBoostPlay: (id) => call("fps_boost_play", { id }),
  fpsSetBoost: (on) => call("fps_set_boost", { on }),
  fivemPlay: (id) => call("fivem_play", { id }),
  fivemServers: () => call("fivem_servers"),
  fivemLaunch: () => call("fivem_launch"),
  mods: () => call("fivem_mods"),
  modToggle: (id, enabled) => call("fivem_mod_toggle", { id, enabled }),
  modSetSave: (name, ids) => call("fivem_mod_set_save", { name, ids }),
  modSetDelete: (name) => call("fivem_mod_set_delete", { name }),
  modSetApply: (name) => call("fivem_mod_set_apply", { name }),
  modsRestore: (ids) => call("fivem_mods_restore", { ids }),
  crashes: () => call("fivem_crashes"),
  fixPlan: () => call("fivem_fix_plan"),
  fixClose: () => call("fivem_fix_close"),
  gta: () => call("fivem_gta"),
  gtaApply: (preset) => call("fivem_gta_apply", { preset }),
  gtaRestore: () => call("fivem_gta_restore"),
  gtaKeep: (preset) => call("fivem_gta_keep", { preset }),

  stats: () => call("stats_snapshot"),
  statsHistory: () => call("stats_history"),
  bottleneck: () => call("stats_bottleneck"),
  gpuCards: () => call("stats_gpu_cards"),
  endProcess: (pid, name, force) => call("stats_end_process", { pid, name, force }),

  connection: () => call("net_connection"),
  speedTest: (onProgress) => call("net_speed_test", { onProgress: channel(onProgress) }),
  cancelSpeed: () => call("net_cancel_speed"),
  speedHistory: () => call("net_speed_history"),
  pings: () => call("net_pings"),
  setTargets: (targets) => call("net_set_targets", { targets }),
  trace: (host, onHop) => call("net_trace", { host, onHop: channel(onHop) }),

  audioDevices: () => call("audio_devices"),
  setDeviceVolume: (id, volume) => call("audio_set_device_volume", { id, volume }),
  setDeviceMute: (id, muted) => call("audio_set_device_mute", { id, muted }),
  audioApps: () => call("audio_apps"),
  setAppVolume: (pid, volume) => call("audio_set_app_volume", { pid, volume }),
  setAppMute: (pid, muted) => call("audio_set_app_mute", { pid, muted }),
  micStatus: () => call("audio_mic_status"),
  micApply: (micName, remove) => call("audio_mic_apply", { micName, remove }),
  audioOpen: (target) => call("audio_open", { target }),

  catalog: () => call("apps_catalog"),
  searchApps: (query) => call("apps_search", { query }),
  installedApps: (fresh) => call("apps_installed", { fresh }),
  appUpdates: () => call("apps_updates"),
  runApp: (action, id, onProgress) => call("apps_run", { action, id, onProgress: channel(onProgress) }),
  installFile: (path) => call("apps_install_file", { path }),

  tweaks: () => call("opt_tweaks"),
  setTweak: (id, on) => call("opt_tweak_set", { id, on }),
  dns: () => call("net_dns"),
  dnsBench: (servers) => call("net_dns_bench", { servers }),
  setDns: (adapter, servers) => call("net_dns_set", { adapter, servers }),

  heatmap: (utcOffset) => call("fivem_heatmap", { utcOffset }),
  badges: (utcOffset) => call("fivem_badges", { utcOffset }),
  modBackups: () => call("fivem_backups"),
  backupMods: () => call("fivem_backup_now"),
  restoreMods: (id) => call("fivem_backup_restore", { id }),
  wrap: (utcOffset) => call("games_wrap", { utcOffset }),
  savePng: (path, data) => call("games_save_png", { path, data }),

  overlayShow: (visible) => call("overlay_show", { visible }),
  autostart: () => call("app_autostart"),
  setAutostart: (enabled) => call("app_set_autostart", { enabled }),
  quit: () => call("app_quit"),
  gamesRunning: () => call("games_running"),
  backup: (path, window) => call("app_backup", { path, window }),
  restore: (path) => call("app_restore", { path }),
  slotWatch: (on) => call("fivem_slot_watch", { on }),
  slotWatching: () => call("fivem_slot_watching"),

  startupApps: () => call("opt_startup_list"),
  setStartup: (id, enabled) => call("opt_startup_set", { id, enabled }),
  powerPlans: () => call("opt_power_plans"),
  setPower: (guid) => call("opt_power_set", { guid }),
  addUltimate: () => call("opt_power_add_ultimate"),
};

export const hub: HubApi = isTauri() ? tauriHub : createHubMock();

/** Seconds east of UTC, for "next restart" and "your week" in local time. */
export const utcOffset = () => -new Date().getTimezoneOffset() * 60;
