// Mirrors the Rust types in crates/hub and src-tauri/src/hub (camelCase).

export type Source = "steam" | "epic" | "custom";

export interface Game {
  id: string;
  source: Source;
  name: string;
  installDir: string;
  size: number;
  lastPlayed: number | null;
  playtimeMins: number | null;
  cover: string | null;
  launch: string;
}

export interface GameProfile {
  enabled: boolean;
  closeApps: string[];
  powerPlan: string | null;
  smartMix: boolean;
}

export interface ActiveSession {
  gameId: string;
  gameName: string;
  started: number;
  previousPlan: string | null;
  closed: [string, string | null][];
  smartMixWas: boolean | null;
}

export interface Pick {
  gameId: string;
  reason: string;
}

export interface Target {
  name: string;
  address: string;
}

export interface SmartMixGroup {
  name: string;
  apps: string[];
}

export interface SmartMixConfig {
  enabled: boolean;
  groups: SmartMixGroup[];
  duckTo: number;
}

export interface Alerts {
  serverOnline: boolean;
  crew: boolean;
  pingSpike: boolean;
  temps: boolean;
}

export interface AutoClean {
  enabled: boolean;
  everyDays: number;
  lastRun: number;
}

export interface HubSettings {
  serverCode: string | null;
  serverName: string | null;
  servers: SavedServer[];
  crew: string[];
  autoJoin: boolean;
  pingTargets: Target[];
  smartMix: SmartMixConfig;
  profiles: { games: Record<string, GameProfile> };
  customGames: { name: string; exe: string }[];
  raceReadyClose: string[];
  alerts: Alerts;
  autoClean: AutoClean;
  closeToTray: boolean;
  breakReminderMins: number;
  gtaKeep: string | null;
  gameBoost: boolean;
  gpuPrefsSet: string[];
}

export interface Player {
  name: string;
  id: number;
  ping: number;
}

export interface ServerStatus {
  code: string;
  online: boolean;
  name: string;
  description: string;
  players: number;
  maxPlayers: number;
  gameBuild: string | null;
  pureLevel: number;
  pureNote: string | null;
  endpoint: string | null;
  pingMs: number | null;
  playerList: Player[] | null;
  resources: number;
  checkedAt: number;
}

export interface Week {
  hours: number;
  sessions: number;
  longestMins: number;
  streak: number;
  perDay: number[];
}

/** A game on the Optimize page's Max FPS tab. */
export interface FpsGame {
  id: string;
  name: string;
  blurb: string;
  found: boolean;
  applied: boolean;
  hasBackup: boolean;
  running: boolean;
  libraryId: string | null;
}

export interface FpsApplied {
  changed: number;
  queued: boolean;
}

/** One row in "My servers". */
export interface ServerRow {
  id: string;
  name: string;
  online: boolean;
  players: number;
  maxPlayers: number;
  pingMs: number | null;
  main: boolean;
}

export interface SavedServer {
  id: string;
  name: string;
}

export interface FivemOverview {
  installed: boolean;
  running: boolean;
  gameRunning: boolean;
  serverCode: string | null;
  servers: SavedServer[];
  server: ServerStatus | null;
  serverError: string | null;
  restartSchedule: number[];
  nextRestart: number | null;
  crew: string[];
  crewOnline: string[];
  autoJoin: boolean;
  week: Week;
  players24h: [number, number][];
}

export interface ModItem {
  id: string;
  kind: "mods" | "plugins";
  name: string;
  size: number;
  modified: number;
  enabled: boolean;
}

export interface ModSets {
  sets: Record<string, string[]>;
  active: string | null;
}

export interface ModsOverview {
  appDir: string | null;
  items: ModItem[];
  sets: ModSets;
  fivemRunning: boolean;
}

export interface CrashReport {
  when: number;
  file: string;
  title: string;
  detail: string;
  fixes: string[];
  evidence: string;
}

export interface Crashes {
  reports: CrashReport[];
  dumps: number;
  dumpBytes: number;
}

export interface GtaPreset {
  id: string;
  name: string;
  blurb: string;
  values: [string, string][];
}

export interface GtaSettingsFile {
  which: "gta" | "fivem";
  label: string;
  path: string;
}

export interface GtaApplied {
  changed: number;
  files: number;
  /** The game was open: it goes on when the game closes. */
  queued: boolean;
}

export interface GtaOverview {
  /** FiveM's own copy and GTA's (whichever exist). */
  files: GtaSettingsFile[];
  current: string | null;
  presets: GtaPreset[];
  hasBackup: boolean;
  gameRunning: boolean;
  /** Preset kept in place after GTA/FiveM closes, if any. */
  keep: string | null;
  /** Preset waiting for the game to close. */
  pending: string | null;
}

export interface ProcInfo {
  pid: number;
  name: string;
  exe: string | null;
  cpu: number;
  memory: number;
  protected: boolean;
}

export interface GpuLive {
  name: string;
  driver: string;
  usage: number;
  temp: number | null;
  vramUsed: number;
  vramTotal: number;
  powerWatts: number | null;
  clockMhz: number | null;
  fan: number | null;
}

export interface StatsSnapshot {
  at: number;
  cpuName: string;
  cpu: number;
  cores: number[];
  cpuMhz: number;
  cpuTemp: number | null;
  temps: { label: string; celsius: number }[];
  ramUsed: number;
  ramTotal: number;
  swapUsed: number;
  swapTotal: number;
  uptimeSecs: number;
  gpu: GpuLive | null;
  disks: { mount: string; name: string; total: number; free: number }[];
  topCpu: ProcInfo[];
  topMemory: ProcInfo[];
  processCount: number;
}

export interface StatsPoint {
  at: number;
  cpu: number;
  gpu: number | null;
  cpuTemp: number | null;
  gpuTemp: number | null;
  ram: number;
}

export interface Verdict {
  kind: string;
  title: string;
  detail: string;
  fix: string;
}

export interface GpuCard {
  info: { name: string; driverVersion: string; driverDate: number | null };
  friendlyVersion: string | null;
  advice: string | null;
}

export interface Adapter {
  name: string;
  description: string;
  kind: string;
  mac: string;
  ipv4: string[];
  ipv6: string[];
  gateway: string[];
  dns: string[];
  dhcp: boolean;
  connected: boolean;
}

export interface Wifi {
  ssid: string;
  radio: string;
  band: string;
  channel: string;
  signal: number | null;
  rxMbps: number | null;
  txMbps: number | null;
}

export interface Connection {
  adapters: Adapter[];
  active: Adapter | null;
  wifi: Wifi | null;
  tip: string | null;
}

export interface SpeedResult {
  at: number;
  downloadMbps: number;
  uploadMbps: number;
  pingMs: number;
  jitterMs: number;
  server: string;
}

export interface SpeedProgress {
  phase: "ping" | "download" | "upload";
  value: number;
  done: number;
}

export interface PingStats {
  avg: number | null;
  min: number | null;
  jitter: number | null;
  loss: number;
}

export interface TargetStatus {
  target: Target;
  history: [number, number | null][];
  stats: PingStats;
  last: number | null;
}

export interface Hop {
  n: number;
  address: string | null;
  times: (number | null)[];
  avg: number | null;
  zone: string;
}

export interface TraceResult {
  host: string;
  hops: Hop[];
  breakdown: { homeMs: number; ispMs: number; internetMs: number; totalMs: number; verdict: string } | null;
}

export interface AudioDevice {
  id: string;
  name: string;
  kind: "output" | "input";
  isDefault: boolean;
  volume: number;
  muted: boolean;
}

export interface AppAudio {
  pid: number;
  name: string;
  volume: number;
  muted: boolean;
  peak: number;
  group: string | null;
}

export interface MicSetup {
  apoInstalled: boolean;
  presetApplied: boolean;
  vbCable: boolean;
  micName: string | null;
  configurator: string | null;
  nextStep: string;
}

export interface StartupApp {
  id: string;
  name: string;
  command: string;
  scope: string;
  enabled: boolean;
  impact: "high" | "medium" | "low";
  advice: string;
  needsAdmin: boolean;
}

export interface PowerPlan {
  guid: string;
  name: string;
  active: boolean;
}

export interface Check {
  id: string;
  label: string;
  status: "ok" | "warn" | "fix";
  detail: string;
}

export interface HubEvent {
  kind: string;
  tone: "info" | "good" | "warn" | "bad";
  title: string;
  body: string | null;
}

export interface CatalogApp {
  id: string;
  name: string;
  category: string;
  blurb: string;
}

export interface Bundle {
  id: string;
  name: string;
  blurb: string;
  apps: string[];
}

export interface Catalog {
  winget: string | null;
  apps: CatalogApp[];
  bundles: Bundle[];
}

export interface Package {
  name: string;
  id: string;
  version: string;
  available: string | null;
  source: string;
}

export interface InstallProgress {
  percent: number;
  line: string;
}

export interface TweakState {
  id: string;
  name: string;
  blurb: string;
  category: string;
  admin: boolean;
  restart: boolean;
  impact: string;
  on: boolean;
  canUndo: boolean;
}

export interface DnsProvider {
  id: string;
  name: string;
  servers: string[];
  blurb: string;
}

export interface DnsOverview {
  adapter: string | null;
  current: string[];
  manual: boolean;
  presets: DnsProvider[];
}

export interface DnsBench {
  server: string;
  avgMs: number | null;
  failed: number;
}

export interface Heatmap {
  cells: (number | null)[][];
  quietest: string | null;
  busiest: string | null;
}

export interface Badge {
  id: string;
  name: string;
  how: string;
  earned: boolean;
  progress: string | null;
}

export interface ModBackup {
  id: string;
  created: number;
  size: number;
  items: number;
}

export interface Wrap {
  weekStart: number;
  hours: number;
  sessions: number;
  gamesPlayed: number;
  topGame: [string, number] | null;
  longest: [string, number] | null;
  fivemHours: number;
  perDay: number[];
}
