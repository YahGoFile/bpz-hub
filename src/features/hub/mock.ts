// Sample backend for the browser preview (npm run dev). Inside Wain Hub on
// Windows the real one is used. Numbers move a little so it feels live.
import type { HubApi } from "./api";
import type * as T from "./types";

const GB = 1_000_000_000;
const now = () => Math.floor(Date.now() / 1000);
const wait = (ms: number) => new Promise((r) => setTimeout(r, ms));
const jiggle = (base: number, spread: number) => Math.max(0, base + (Math.random() - 0.5) * spread);
const DAY = 86_400;

/** Same rules as the Rust parser (crates/hub/src/fivem/server.rs), for the preview. */
export function parseServer(input: string): string | null {
  let t = input.trim().replace(/^["'<]|["'>]$/g, "");
  for (const p of ["connect ", "fivem://connect/", "https://", "http://", "www."]) if (t.toLowerCase().startsWith(p)) t = t.slice(p.length).trim();
  const m = t.match(/(?:cfx\.re\/join\/|\/servers\/detail\/|\/join\/)([A-Za-z0-9]+)/i);
  if (m) return m[1]!.length >= 4 && m[1]!.length <= 12 ? m[1]!.toLowerCase() : null;
  t = t.replace(/\/+$/, "");
  const hostPort = t.match(/^([A-Za-z0-9.-]+):(\d{1,5})$/);
  if (hostPort) return Number(hostPort[2]) > 0 && Number(hostPort[2]) < 65536 ? `${hostPort[1]!.toLowerCase()}:${hostPort[2]}` : null;
  if (/^[A-Za-z0-9-]+(\.[A-Za-z0-9-]+)+$/.test(t)) return `${t.toLowerCase()}:30120`;
  return /^[A-Za-z0-9]{4,12}$/.test(t) ? t.toLowerCase() : null;
}

/** The preview has no internet, so each server gets a made-up name from its code. */
function sampleName(ref: string): string {
  const names = ["Sunset City RP", "Harbour Heights Roleplay", "Blue Line Policing", "Southside Street Racing", "Outback RP", "Neon Nights", "Coastline County", "Northside Drift Club"];
  const n = [...ref].reduce((h, c) => (h * 31 + c.charCodeAt(0)) % 1000, 7);
  return names[n % names.length]!;
}

export function createHubMock(): HubApi {
  let settings: T.HubSettings = {
    serverCode: null,
    serverName: null,
    servers: [],
    crew: ["Jonno", "Kez", "Maz"],
    autoJoin: false,
    pingTargets: [
      { name: "Cloudflare (Sydney or nearest)", address: "1.1.1.1:443" },
      { name: "Google", address: "8.8.8.8:443" },
    ],
    smartMix: {
      enabled: false,
      duckTo: 0.3,
      groups: [
        { name: "Voice", apps: ["discord.exe", "teamspeak.exe"] },
        { name: "Game", apps: ["gta5.exe", "fivem_b3095_gtaprocess.exe"] },
        { name: "Music", apps: ["spotify.exe", "chrome.exe"] },
      ],
    },
    profiles: { games: { "steam:271590": { enabled: true, closeApps: ["chrome.exe"], powerPlan: "8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c", smartMix: true } } },
    customGames: [],
    raceReadyClose: ["chrome.exe", "msedge.exe", "EpicGamesLauncher.exe"],
    alerts: { serverOnline: true, crew: true, pingSpike: true, temps: true },
    autoClean: { enabled: true, everyDays: 7, lastRun: now() - DAY * 3 },
    closeToTray: true,
    breakReminderMins: 120,
    gtaKeep: null,
    gameBoost: true,
    gpuPrefsSet: [],
  };
  let session: T.ActiveSession | null = null;
  const games: T.Game[] = [
    { id: "steam:271590", source: "steam", name: "Grand Theft Auto V", installDir: "D:\\SteamLibrary\\steamapps\\common\\Grand Theft Auto V", size: 105 * GB, lastPlayed: now() - 3600 * 5, playtimeMins: 61_200, cover: null, launch: "" },
    { id: "epic:Sugar", source: "epic", name: "Rocket League", installDir: "D:\\Epic\\rocketleague", size: 28 * GB, lastPlayed: now() - DAY * 6, playtimeMins: 9_800, cover: null, launch: "" },
    { id: "steam:1172470", source: "steam", name: "Apex Legends", installDir: "D:\\SteamLibrary\\steamapps\\common\\Apex Legends", size: 75 * GB, lastPlayed: now() - DAY * 41, playtimeMins: 14_300, cover: null, launch: "" },
    { id: "steam:244210", source: "steam", name: "Assetto Corsa", installDir: "D:\\SteamLibrary\\steamapps\\common\\assettocorsa", size: 33 * GB, lastPlayed: now() - DAY * 12, playtimeMins: 4_100, cover: null, launch: "" },
    { id: "steam:252490", source: "steam", name: "Rust", installDir: "D:\\SteamLibrary\\steamapps\\common\\Rust", size: 38 * GB, lastPlayed: now() - DAY * 90, playtimeMins: 2_200, cover: null, launch: "" },
    { id: "epic:Fortnite", source: "epic", name: "Fortnite", installDir: "C:\\Program Files\\Epic Games\\Fortnite", size: 52 * GB, lastPlayed: null, playtimeMins: null, cover: null, launch: "" },
    { id: "steam:1551360", source: "steam", name: "Forza Horizon 5", installDir: "D:\\SteamLibrary\\steamapps\\common\\ForzaHorizon5", size: 118 * GB, lastPlayed: now() - DAY * 3, playtimeMins: 7_700, cover: null, launch: "" },
  ];
  const serverOnline = true;
  const restartsAt = (() => {
    const d = new Date();
    d.setHours(6, 0, 0, 0);
    let t = Math.floor(d.getTime() / 1000);
    if (t < now()) t += DAY;
    return t;
  })();
  const players = () => (serverOnline ? Math.round(jiggle(212, 8)) : 0);
  const playerList: T.Player[] = ["Jonno", "Kez", "Officer Dingo", "Bazza_V", "Sheila", "Mick Taylor", "Tradie Tom", "Gazza", "Shazza", "Robbo"].map((name, i) => ({ name, id: i + 1, ping: 20 + i * 3 }));
  const server = (): T.ServerStatus => ({
    code: settings.serverCode ?? "",
    online: serverOnline,
    name: settings.serverName ?? "Your server",
    description: "Serious Aussie RP. Whitelisted jobs, custom cars.",
    players: players(),
    maxPlayers: 400,
    gameBuild: "3095",
    pureLevel: 1,
    pureNote: "Pure mode 1: only audio and graphics mods load. Car and weapon mods in your mods folder are ignored.",
    endpoint: "203.0.113.9:30120",
    pingMs: serverOnline ? jiggle(28, 6) : null,
    playerList: serverOnline ? playerList : null,
    resources: 486,
    checkedAt: now(),
  });
  let mods: T.ModItem[] = [
    { id: "mods/Real Aussie Cars.rpf", kind: "mods", name: "Real Aussie Cars.rpf", size: 2.4 * GB, modified: now() - DAY * 20, enabled: true },
    { id: "mods/NVE Lite.rpf", kind: "mods", name: "NVE Lite.rpf", size: 1.1 * GB, modified: now() - DAY * 60, enabled: true },
    { id: "mods/Better Sirens.rpf", kind: "mods", name: "Better Sirens.rpf", size: 38_000_000, modified: now() - DAY * 9, enabled: false },
    { id: "plugins/dxgi.dll", kind: "plugins", name: "dxgi.dll", size: 4_200_000, modified: now() - DAY * 30, enabled: true },
    { id: "plugins/reshade-shaders", kind: "plugins", name: "reshade-shaders", size: 64_000_000, modified: now() - DAY * 30, enabled: true },
    { id: "plugins/RP Visuals.ini", kind: "plugins", name: "RP Visuals.ini", size: 12_000, modified: now() - DAY * 2, enabled: true },
  ];
  let sets: T.ModSets = { sets: { "RP visuals": ["mods/NVE Lite.rpf", "plugins/dxgi.dll", "plugins/reshade-shaders", "plugins/RP Visuals.ini"], Clean: [] }, active: "RP visuals" };
  let gtaCurrent: string | null = "balanced";
  const speedHistory: T.SpeedResult[] = [
    { at: now() - DAY * 2, downloadMbps: 94.2, uploadMbps: 19.6, pingMs: 11.4, jitterMs: 1.8, server: "Cloudflare SYD" },
    { at: now() - DAY * 9, downloadMbps: 88.7, uploadMbps: 18.9, pingMs: 12.9, jitterMs: 2.6, server: "Cloudflare SYD" },
  ];
  const pingHistory = (base: number) => Array.from({ length: 60 }, (_, i): [number, number | null] => [now() - (60 - i) * 30, i === 41 ? null : jiggle(base, base * 0.25) + (i === 22 ? base * 2 : 0)]);
  const pingSets = new Map<string, [number, number | null][]>();
  let startup: T.StartupApp[] = [
    { id: "HKCU|Run|Discord", name: "Discord", command: "Update.exe --processStart Discord.exe", scope: "Current user", enabled: true, impact: "high", advice: "Safe to turn off. Opens when you start it yourself.", needsAdmin: false },
    { id: "HKCU|Run|Steam", name: "Steam", command: "steam.exe -silent", scope: "Current user", enabled: true, impact: "high", advice: "Safe to turn off. Opens when you start it yourself.", needsAdmin: false },
    { id: "HKCU|Run|EpicGamesLauncher", name: "EpicGamesLauncher", command: "EpicGamesLauncher.exe -silent", scope: "Current user", enabled: true, impact: "high", advice: "Safe to turn off. Opens when you start it yourself.", needsAdmin: false },
    { id: "HKCU|Run|Spotify", name: "Spotify", command: "Spotify.exe /minimized", scope: "Current user", enabled: false, impact: "high", advice: "Safe to turn off. Opens when you start it yourself.", needsAdmin: false },
    { id: "HKCU|Run|OneDrive", name: "OneDrive", command: "OneDrive.exe /background", scope: "Current user", enabled: true, impact: "high", advice: "Safe to turn off. Opens when you start it yourself.", needsAdmin: false },
    { id: "HKLM|Run|Logitech G HUB", name: "Logitech G HUB", command: "lghub_system_tray.exe", scope: "All users", enabled: true, impact: "high", advice: "Safe to turn off. Opens when you start it yourself.", needsAdmin: true },
    { id: "HKCU|StartupFolder|Medal.lnk", name: "Medal", command: "Startup\\Medal.lnk", scope: "Current user", enabled: true, impact: "medium", advice: "Usually safe to turn off if you don't need it straight away.", needsAdmin: false },
    { id: "HKLM|Run|RtkAudUService", name: "RtkAudUService", command: "RtkAudUService64.exe", scope: "All users", enabled: true, impact: "low", advice: "Keep: Realtek audio driver", needsAdmin: true },
    { id: "HKLM|Run|SecurityHealth", name: "SecurityHealth", command: "SecurityHealthSystray.exe", scope: "All users", enabled: true, impact: "low", advice: "Keep: Windows Security", needsAdmin: true },
  ];
  let plans: T.PowerPlan[] = [
    { guid: "381b4222-f694-41f0-9685-ff5bb260df2e", name: "Balanced", active: true },
    { guid: "8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c", name: "High performance", active: false },
    { guid: "a1841308-3541-4fab-bc81-f71556f20b4a", name: "Power saver", active: false },
  ];
  let devices: T.AudioDevice[] = [
    { id: "o1", name: "Headphones (Arctis Nova 7)", kind: "output", isDefault: true, volume: 0.62, muted: false },
    { id: "o2", name: "Speakers (Realtek(R) Audio)", kind: "output", isDefault: false, volume: 0.4, muted: false },
    { id: "o3", name: "LG ULTRAGEAR (NVIDIA High Definition Audio)", kind: "output", isDefault: false, volume: 1, muted: false },
    { id: "i1", name: "Microphone (Arctis Nova 7)", kind: "input", isDefault: true, volume: 0.8, muted: false },
    { id: "i2", name: "Microphone (Yeti Stereo Microphone)", kind: "input", isDefault: false, volume: 0.7, muted: false },
  ];
  let apps: T.AppAudio[] = [
    { pid: 101, name: "Discord.exe", volume: 1, muted: false, peak: 0, group: "Voice" },
    { pid: 202, name: "FiveM_b3095_GTAProcess.exe", volume: 0.8, muted: false, peak: 0, group: "Game" },
    { pid: 303, name: "Spotify.exe", volume: 0.45, muted: false, peak: 0, group: "Music" },
    { pid: 404, name: "chrome.exe", volume: 0.7, muted: false, peak: 0, group: "Music" },
  ];
  let micApplied = false;
  const history: T.StatsPoint[] = Array.from({ length: 150 }, (_, i) => ({
    at: now() - (150 - i) * 2,
    cpu: jiggle(34, 14),
    gpu: jiggle(i > 60 ? 94 : 30, 8),
    cpuTemp: jiggle(62, 4),
    gpuTemp: jiggle(i > 60 ? 71 : 48, 3),
    ram: jiggle(48, 2),
  }));

  const procs = (): T.ProcInfo[] => [
    { pid: 9120, name: "FiveM_b3095_GTAProcess.exe", exe: null, cpu: jiggle(22, 5), memory: 6.1 * GB, protected: false },
    { pid: 4410, name: "chrome.exe", exe: null, cpu: jiggle(4, 3), memory: 1.9 * GB, protected: false },
    { pid: 3820, name: "Discord.exe", exe: null, cpu: jiggle(2, 1), memory: 0.62 * GB, protected: false },
    { pid: 1220, name: "dwm.exe", exe: null, cpu: jiggle(1.5, 1), memory: 0.21 * GB, protected: true },
    { pid: 5512, name: "Spotify.exe", exe: null, cpu: jiggle(0.8, 0.5), memory: 0.38 * GB, protected: false },
    { pid: 772, name: "svchost.exe", exe: null, cpu: jiggle(0.6, 0.4), memory: 0.12 * GB, protected: true },
    { pid: 6120, name: "bpz-hub.exe", exe: null, cpu: jiggle(0.4, 0.2), memory: 0.09 * GB, protected: true },
    { pid: 2280, name: "steamwebhelper.exe", exe: null, cpu: jiggle(0.3, 0.2), memory: 0.44 * GB, protected: false },
  ];

  const catalogApps: T.CatalogApp[] = [
    { id: "Valve.Steam", name: "Steam", category: "Game launchers", blurb: "The big one." },
    { id: "EpicGames.EpicGamesLauncher", name: "Epic Games", category: "Game launchers", blurb: "Fortnite, Rocket League and free weekly games." },
    { id: "RockstarGames.Launcher", name: "Rockstar Games Launcher", category: "Game launchers", blurb: "Needed for GTA V and FiveM." },
    { id: "Cfx.re.FiveM", name: "FiveM", category: "Game launchers", blurb: "GTA V roleplay servers." },
    { id: "Blizzard.BattleNet", name: "Battle.net", category: "Game launchers", blurb: "Blizzard and Call of Duty." },
    { id: "Discord.Discord", name: "Discord", category: "Chat", blurb: "Voice and text with your crew." },
    { id: "TeamSpeakSystems.TeamSpeakClient", name: "TeamSpeak", category: "Chat", blurb: "Low-latency voice, used by some RP servers." },
    { id: "OBSProject.OBSStudio", name: "OBS Studio", category: "Stream and record", blurb: "Streaming and recording, free." },
    { id: "MedalB.V.Medal", name: "Medal", category: "Stream and record", blurb: "Clip your best moments." },
    { id: "Spotify.Spotify", name: "Spotify", category: "Music and video", blurb: "Music." },
    { id: "VideoLAN.VLC", name: "VLC", category: "Music and video", blurb: "Plays any video file." },
    { id: "Google.Chrome", name: "Chrome", category: "Browsers", blurb: "Google's browser." },
    { id: "Opera.OperaGX", name: "Opera GX", category: "Browsers", blurb: "The gaming browser, with RAM and CPU limits." },
    { id: "Guru3D.Afterburner", name: "MSI Afterburner", category: "PC tools", blurb: "GPU overclocking, fan curves and the FPS overlay." },
    { id: "REALiX.HWiNFO", name: "HWiNFO", category: "PC tools", blurb: "Every sensor in your PC." },
    { id: "7zip.7zip", name: "7-Zip", category: "PC tools", blurb: "Opens .zip, .rar and .7z." },
    { id: "Microsoft.VCRedist.2015+.x64", name: "Visual C++ Redistributable", category: "Game essentials", blurb: "Many games won't start without it." },
    { id: "Microsoft.DirectX", name: "DirectX End-User Runtime", category: "Game essentials", blurb: "Older DirectX files GTA V and others need." },
  ];
  let installedApps: T.Package[] = [
    { name: "Steam", id: "Valve.Steam", version: "2.10.91.91", available: null, source: "winget" },
    { name: "Discord", id: "Discord.Discord", version: "1.0.9170", available: "1.0.9180", source: "winget" },
    { name: "Google Chrome", id: "Google.Chrome", version: "131.0.6778.86", available: "131.0.6778.109", source: "winget" },
    { name: "Spotify", id: "Spotify.Spotify", version: "1.2.52.442", available: null, source: "winget" },
    { name: "7-Zip 24.08 (x64)", id: "7zip.7zip", version: "24.08", available: null, source: "winget" },
    { name: "Microsoft Visual C++ 2015-2022 Redistributable (x64)", id: "Microsoft.VCRedist.2015+.x64", version: "14.40.33810.0", available: "14.42.34433.0", source: "winget" },
    { name: "MSI Afterburner 4.6.5", id: "Guru3D.Afterburner", version: "4.6.5", available: null, source: "winget" },
  ];
  let tweaks: T.TweakState[] = [
    { id: "game-mode", name: "Game Mode on", blurb: "Windows gives the game priority and holds back updates while you play.", category: "Gaming", admin: false, restart: false, impact: "Small but free", on: true, canUndo: false },
    { id: "game-dvr-off", name: "Background recording off", blurb: "Stops Xbox Game Bar quietly recording gameplay in the background. Use Medal or NVIDIA for clips instead.", category: "Gaming", admin: false, restart: false, impact: "Can add FPS", on: false, canUndo: false },
    { id: "mouse-accel-off", name: "Mouse acceleration off", blurb: "Turns off \"Enhance pointer precision\" so the same hand movement always turns the same amount. Better aim.", category: "Gaming", admin: false, restart: false, impact: "Big for aim", on: false, canUndo: false },
    { id: "gpu-scheduling", name: "Hardware GPU scheduling", blurb: "Lets the graphics card manage its own memory. Needed for DLSS Frame Generation.", category: "Gaming", admin: true, restart: true, impact: "Needed for Frame Gen", on: true, canUndo: false },
    { id: "network-throttling-off", name: "Network throttling off", blurb: "Stops Windows limiting network traffic while media plays. May help ping stability.", category: "Network", admin: true, restart: true, impact: "May help", on: false, canUndo: false },
    { id: "transparency-off", name: "Transparency effects off", blurb: "Plain taskbar and menus. A little less GPU work on older cards.", category: "Windows", admin: false, restart: false, impact: "Small", on: false, canUndo: false },
    { id: "startup-delay-off", name: "Faster startup apps", blurb: "Removes Windows' 10 second delay before startup apps open.", category: "Windows", admin: false, restart: false, impact: "Quicker boot", on: false, canUndo: false },
    { id: "web-search-off", name: "No web results in Start", blurb: "Start menu search only shows your apps and files, not Bing.", category: "Windows", admin: false, restart: true, impact: "Faster search", on: false, canUndo: false },
    { id: "file-extensions", name: "Show file extensions", blurb: "Shows .exe, .zip and so on, so a fake \"photo.jpg.exe\" is easy to spot.", category: "Windows", admin: false, restart: false, impact: "Safer", on: true, canUndo: false },
  ];
  let autostartOn = false;
  let slotWatchOn = false;
  let gtaKeep: string | null = null;
  const fpsGames = [
    { id: "gta", name: "GTA V and FiveM", blurb: "Every setting turned down for the most FPS, except textures: those stay as you set them.", found: true, applied: false, hasBackup: true, running: false, libraryId: "steam:271590" },
    { id: "fortnite", name: "Fortnite", blurb: "Shadows, effects, post processing and grass off, view distance Medium, no frame cap. Textures untouched.", found: true, applied: false, hasBackup: false, running: false, libraryId: "epic:Fortnite" },
    { id: "apex", name: "Apex Legends", blurb: "Sun shadows, ambient occlusion, volumetric light, decals and V-Sync off. Texture budget untouched.", found: false, applied: false, hasBackup: false, running: false, libraryId: null },
    { id: "rocket-league", name: "Rocket League", blurb: "V-Sync, motion blur, shadows, bloom and the other effects off. Texture detail untouched.", found: true, applied: true, hasBackup: true, running: false, libraryId: null },
    { id: "minecraft", name: "Minecraft (Java)", blurb: "Fast graphics, 8 chunk render distance, smooth lighting, clouds and V-Sync off. Resource packs untouched.", found: false, applied: false, hasBackup: false, running: false, libraryId: null },
  ];
  let dnsCurrent = { servers: ["192.168.1.1"], manual: false };
  let backups: T.ModBackup[] = [{ id: `mods-${now() - DAY * 4}`, created: now() - DAY * 4, size: 3.6 * GB, items: 6 }];

  return {
    async catalog() {
      await wait(300);
      return {
        winget: "v1.9.25200",
        apps: catalogApps,
        bundles: [
          { id: "fivem-ready", name: "FiveM ready", blurb: "Everything to get on a FiveM server: Rockstar launcher, FiveM, Discord and the runtimes GTA needs.", apps: ["Microsoft.VCRedist.2015+.x64", "Microsoft.DirectX", "RockstarGames.Launcher", "Cfx.re.FiveM", "Discord.Discord"] },
          { id: "new-pc", name: "New gaming PC", blurb: "Steam, Epic, Discord, a browser, 7-Zip, VLC and the game runtimes.", apps: ["Microsoft.VCRedist.2015+.x64", "Microsoft.DirectX", "Valve.Steam", "EpicGames.EpicGamesLauncher", "Discord.Discord", "Google.Chrome", "7zip.7zip", "VideoLAN.VLC"] },
          { id: "streamer", name: "Streamer kit", blurb: "OBS, Medal for clips, Spotify.", apps: ["OBSProject.OBSStudio", "MedalB.V.Medal", "Spotify.Spotify"] },
          { id: "tuner", name: "PC tuner", blurb: "MSI Afterburner and HWiNFO.", apps: ["Guru3D.Afterburner", "REALiX.HWiNFO"] },
        ],
      };
    },
    async searchApps(query) {
      await wait(900);
      const q = query.toLowerCase();
      const extra: T.Package[] = [
        { name: "Minecraft Launcher", id: "Mojang.MinecraftLauncher", version: "2.1.3", available: null, source: "winget" },
        { name: "Roblox Player", id: "Roblox.Roblox", version: "0.654", available: null, source: "winget" },
        { name: "WinRAR", id: "RARLab.WinRAR", version: "7.01", available: null, source: "winget" },
        { name: "Audacity", id: "Audacity.Audacity", version: "3.7.0", available: null, source: "winget" },
        { name: "GIMP", id: "GIMP.GIMP", version: "2.10.38", available: null, source: "winget" },
      ];
      return [...catalogApps.map((a) => ({ name: a.name, id: a.id, version: "latest", available: null, source: "winget" })), ...extra].filter((p) => p.name.toLowerCase().includes(q) || p.id.toLowerCase().includes(q));
    },
    async installedApps() {
      await wait(700);
      return structuredClone(installedApps);
    },
    async appUpdates() {
      await wait(900);
      return installedApps.filter((a) => a.available);
    },
    async runApp(action, id, onProgress) {
      onProgress({ percent: -1, line: `Found ${id}` });
      for (let p = 0; p <= 100; p += 10) {
        await wait(120);
        onProgress({ percent: p, line: "" });
      }
      onProgress({ percent: -1, line: "Starting package install..." });
      await wait(500);
      if (action === "uninstall") installedApps = installedApps.filter((a) => a.id !== id);
      else if (action === "upgrade") installedApps = installedApps.map((a) => (a.id === id ? { ...a, version: a.available ?? a.version, available: null } : a));
      else if (!installedApps.some((a) => a.id === id)) installedApps = [...installedApps, { name: catalogApps.find((c) => c.id === id)?.name ?? id, id, version: "1.0", available: null, source: "winget" }];
      return "Done";
    },
    async installFile() {},
    async tweaks() {
      await wait(400);
      return structuredClone(tweaks);
    },
    async setTweak(id, on) {
      await wait(400);
      tweaks = tweaks.map((t) => (t.id === id ? { ...t, on, canUndo: on } : t));
    },
    async dns() {
      await wait(400);
      return {
        adapter: "Ethernet",
        current: dnsCurrent.servers,
        manual: dnsCurrent.manual,
        presets: [
          { id: "cloudflare", name: "Cloudflare", servers: ["1.1.1.1", "1.0.0.1"], blurb: "Usually the fastest. Doesn't sell your data." },
          { id: "google", name: "Google", servers: ["8.8.8.8", "8.8.4.4"], blurb: "Fast and reliable everywhere." },
          { id: "quad9", name: "Quad9", servers: ["9.9.9.9", "149.112.112.112"], blurb: "Blocks known malware sites." },
        ],
      };
    },
    async dnsBench(servers) {
      await wait(1800);
      const base: Record<string, number> = { "1.1.1.1": 9, "8.8.8.8": 14, "9.9.9.9": 21, "192.168.1.1": 31 };
      return servers.map((s) => ({ server: s, avgMs: jiggle(base[s] ?? 25, 4), failed: 0 }));
    },
    async setDns(_adapter, servers) {
      await wait(900);
      dnsCurrent = servers === "auto" ? { servers: ["192.168.1.1"], manual: false } : { servers: servers.split(","), manual: true };
    },
    async heatmap() {
      await wait(200);
      const cells = Array.from({ length: 7 }, (_, d) => Array.from({ length: 24 }, (_, h) => {
        const evening = h >= 18 && h <= 23 ? 200 : 0;
        const night = h < 7 ? -120 : 0;
        const weekend = d >= 4 ? 60 : 0;
        return Math.max(15, Math.round(170 + evening + night + weekend + Math.sin(d * 7 + h) * 25));
      }));
      return { cells, quietest: "Tue 4 am (about 40 players)", busiest: "Sat 9 pm (about 398 players)" };
    },
    async badges() {
      await wait(300);
      return [
        { id: "first-in", name: "First in", how: "Join within 2 minutes of a server restart", earned: true, progress: null },
        { id: "night-owl", name: "Night owl", how: "Play past midnight for 30+ minutes", earned: true, progress: null },
        { id: "marathon", name: "Marathon", how: "One session of 4 hours or more", earned: true, progress: "Longest 4 h 1 min" },
        { id: "streak", name: "On a roll", how: "Play 7 days in a row", earned: false, progress: "3 of 7 days" },
        { id: "regular", name: "Regular", how: "20 sessions", earned: false, progress: "14 of 20" },
        { id: "century", name: "Century", how: "100 hours on FiveM", earned: false, progress: "61 of 100 h" },
        { id: "clean-machine", name: "Clean machine", how: "7 days without a FiveM crash", earned: false, progress: "1 of 7 days" },
      ];
    },
    async modBackups() {
      return structuredClone(backups);
    },
    async backupMods() {
      await wait(1200);
      const b = { id: `mods-${now()}`, created: now(), size: 3.6 * GB, items: 6 };
      backups = [b, ...backups];
      return b;
    },
    async restoreMods() {
      await wait(1200);
      const b = { id: `mods-${now()}`, created: now(), size: 3.6 * GB, items: 6 };
      backups = [b, ...backups];
      return b;
    },
    async wrap() {
      await wait(250);
      const d = new Date();
      d.setHours(0, 0, 0, 0);
      d.setDate(d.getDate() - ((d.getDay() + 6) % 7));
      return { weekStart: Math.floor(d.getTime() / 1000), hours: 21.4, sessions: 11, gamesPlayed: 3, topGame: ["FiveM", 16.2], longest: ["FiveM", 241], fivemHours: 16.2, perDay: [2.1, 3.4, 0, 1.2, 6.1, 6.4, 2.2] };
    },
    async savePng() {},
    async overlayShow() {},
    async autostart() {
      return { enabled: autostartOn };
    },
    async setAutostart(enabled) {
      autostartOn = enabled;
    },
    async quit() {},
    async gamesRunning() {
      return [];
    },
    async backup() {
      await wait(300);
    },
    async restore() {
      await wait(300);
      return window.localStorage.getItem("bpz-hub-settings") ?? "{}";
    },
    async slotWatch(on) {
      slotWatchOn = on;
      return on;
    },
    async slotWatching() {
      return slotWatchOn;
    },
    async settings() {
      await wait(80);
      return structuredClone(settings);
    },
    async saveSettings(next) {
      await wait(80);
      settings = structuredClone(next);
    },
    async games() {
      await wait(400);
      const custom = settings.customGames.map((g): T.Game => ({ id: `custom:${g.exe.toLowerCase()}`, source: "custom", name: g.name, installDir: g.exe, size: 0, lastPlayed: null, playtimeMins: null, cover: null, launch: g.exe }));
      return [...games, ...custom].sort((a, b) => (b.lastPlayed ?? 0) - (a.lastPlayed ?? 0));
    },
    async cover() {
      throw new Error("No cover in the preview.");
    },
    async launch() {
      await wait(200);
    },
    async openFolder() {
      await wait(50);
    },
    async addGame(exe, name) {
      await wait(100);
      settings.customGames.push({ exe, name: name ?? exe.split("\\").pop()?.replace(/\.exe$/i, "") ?? exe });
    },
    async removeGame(id) {
      settings.customGames = settings.customGames.filter((g) => `custom:${g.exe.toLowerCase()}` !== id);
    },
    async pick(crewOn, seed) {
      await wait(300);
      if (crewOn > 0 && seed % 3 !== 2) return { gameId: "steam:271590", reason: `${crewOn} of your crew ${crewOn === 1 ? "is" : "are"} on your server right now.` };
      const pool = ["epic:Sugar", "steam:244210", "steam:1551360"];
      const gameId = pool[seed % pool.length]!;
      const g = games.find((x) => x.id === gameId)!;
      const days = Math.round((now() - (g.lastPlayed ?? 0)) / DAY);
      return { gameId, reason: `Last played ${days} days ago and you've put ${Math.round((g.playtimeMins ?? 0) / 60)} hours in.` };
    },
    async setProfile(id, profile) {
      settings.profiles.games[id] = profile;
    },
    async activeSession() {
      return session;
    },
    async raceCheck() {
      await wait(900);
      return [
        { id: "driver", label: "Graphics driver", status: "warn", detail: "Your graphics driver is about 7 months old. New drivers often fix FiveM crashes and add FPS." },
        { id: "server", label: "Server", status: "ok", detail: settings.serverCode ? `${settings.serverName} is online, ${players()}/400 players, 28 ms.` : "No server pinned yet. Add yours in FiveM." },
        { id: "pure", label: "Pure mode", status: "warn", detail: "The server is pure mode 1, and 2 mods are on. They won't load; switch to your Clean set." },
        { id: "cache", label: "FiveM cache", status: "fix", detail: "7.4 GB of server downloads. Clearing them can fix loading issues (Undo for 24 h)." },
        { id: "power", label: "Power plan", status: plans.find((p) => p.active)?.name === "Balanced" ? "fix" : "ok", detail: "On Balanced. Will switch to High performance and switch back after." },
        { id: "apps", label: "Background apps", status: "fix", detail: "Will close chrome.exe (reopened after)." },
        { id: "mix", label: "Smart Mix", status: settings.smartMix.enabled ? "ok" : "fix", detail: settings.smartMix.enabled ? "On." : "Will turn on so Discord stays clear over the game." },
      ];
    },
    async raceGo() {
      await wait(700);
      const prev = plans.find((p) => p.active)?.guid ?? null;
      plans = plans.map((p) => ({ ...p, active: p.name === "High performance" }));
      session = { gameId: "fivem", gameName: "FiveM", started: now(), previousPlan: prev, closed: [["chrome.exe", "C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe"]], smartMixWas: settings.smartMix.enabled };
      settings.smartMix.enabled = true;
      return session;
    },
    async raceUndo() {
      if (!session) return [];
      plans = plans.map((p) => ({ ...p, active: p.guid === session?.previousPlan }));
      if (session.smartMixWas === false) settings.smartMix.enabled = false;
      session = null;
      return ["Power plan put back", "chrome.exe reopened", "Smart Mix turned off again"];
    },
    async fivem() {
      await wait(250);
      const t = now();
      const day = new Date();
      const weekday = (day.getDay() + 6) % 7;
      const perDay = [2.1, 3.4, 0, 1.2, 4.6, 5.1, 2.2].map((h, i) => (i <= weekday ? h : 0));
      return {
        installed: true,
        running: false,
        gameRunning: false,
        serverCode: settings.serverCode,
        servers: structuredClone(settings.servers),
        server: settings.serverCode ? server() : null,
        serverError: null,
        restartSchedule: [360, 1080],
        nextRestart: restartsAt,
        crew: settings.crew,
        crewOnline: serverOnline ? settings.crew.filter((c) => playerList.some((p) => p.name.toLowerCase() === c.toLowerCase())) : [],
        autoJoin: settings.autoJoin,
        week: { hours: perDay.reduce((a, b) => a + b, 0), sessions: perDay.filter((h) => h > 0).length + 2, longestMins: 241, streak: 3, perDay },
        players24h: Array.from({ length: 96 }, (_, i): [number, number] => {
          const at = t - (96 - i) * 900;
          const hour = new Date(at * 1000).getHours();
          const base = hour >= 18 && hour <= 23 ? 330 : hour < 7 ? 70 : 180;
          return [at, hour === 6 && new Date(at * 1000).getMinutes() < 15 ? 0 : Math.round(jiggle(base, 40))];
        }),
      };
    },
    async fivemRefresh() {
      await wait(400);
      return server();
    },
    async fivemLookup(input) {
      await wait(700);
      const ref = parseServer(input);
      if (!ref) throw new Error("That doesn't look like a server. Paste its cfx.re/join link, the code (like abc123) or its IP:port.");
      return { ...server(), code: ref, name: sampleName(ref), endpoint: "203.0.113.9:30120" };
    },
    async fivemSetServer(input) {
      const found = await this.fivemLookup(input);
      settings.serverCode = found.code;
      settings.serverName = found.name;
      if (!settings.servers.some((x) => x.id === found.code)) settings.servers.push({ id: found.code, name: found.name });
      return server();
    },
    async fivemPin(id) {
      await wait(300);
      const saved = settings.servers.find((x) => x.id === id);
      if (saved) {
        settings.serverCode = saved.id;
        settings.serverName = saved.name;
      }
    },
    async fivemForget(id) {
      settings.servers = settings.servers.filter((x) => x.id !== id);
      if (settings.serverCode === id) {
        settings.serverCode = settings.servers[0]?.id ?? null;
        settings.serverName = settings.servers[0]?.name ?? null;
      }
    },
    async fivemJoin() {
      await wait(200);
    },
    async fpsGames() {
      await wait(300);
      return fpsGames.map((g) => ({ ...g }));
    },
    async fpsApply(id) {
      await wait(400);
      const g = fpsGames.find((x) => x.id === id);
      if (!g?.found) throw new Error("Couldn't find its settings. Start the game once so it creates them, then try again.");
      const changed = g.applied ? 0 : 9;
      g.applied = true;
      g.hasBackup = g.hasBackup || changed > 0;
      return { changed, queued: false };
    },
    async fpsRestore(id) {
      await wait(300);
      const g = fpsGames.find((x) => x.id === id);
      if (g) g.applied = false;
    },
    async fpsSetBoost(on) {
      settings.gameBoost = on;
    },
    async fpsBoostPlay(id) {
      return this.fpsApply(id);
    },
    async fivemPlay(id) {
      await this.fivemPin(id);
      await wait(200);
    },
    async fivemServers() {
      await wait(350);
      return settings.servers.map((sv, i) => ({
        id: sv.id,
        name: sv.name,
        online: i !== 2,
        players: i === 2 ? 0 : 40 + i * 23,
        maxPlayers: i === 2 ? 0 : 128,
        pingMs: i === 2 ? null : 28 + i * 11,
        main: sv.id === settings.serverCode,
      }));
    },
    async fivemLaunch() {
      await wait(200);
    },
    async mods() {
      await wait(250);
      return { appDir: "C:\\Users\\Ray\\AppData\\Local\\FiveM\\FiveM.app", items: structuredClone(mods), sets: structuredClone(sets), fivemRunning: false };
    },
    async modToggle(id, enabled) {
      await wait(120);
      mods = mods.map((m) => (m.id === id ? { ...m, enabled } : m));
    },
    async modSetSave(name, ids) {
      sets = { sets: { ...sets.sets, [name]: ids }, active: name };
      return structuredClone(sets);
    },
    async modSetDelete(name) {
      const next = { ...sets.sets };
      delete next[name];
      sets = { sets: next, active: sets.active === name ? null : sets.active };
      return structuredClone(sets);
    },
    async modSetApply(name) {
      await wait(300);
      const before = mods.filter((m) => m.enabled).map((m) => m.id);
      const wanted = sets.sets[name] ?? [];
      mods = mods.map((m) => ({ ...m, enabled: wanted.includes(m.id) }));
      sets = { ...sets, active: name };
      return before;
    },
    async modsRestore(ids) {
      mods = mods.map((m) => ({ ...m, enabled: ids.includes(m.id) }));
    },
    async crashes() {
      await wait(500);
      return {
        dumps: 14,
        dumpBytes: 3.2 * GB,
        reports: [
          { when: now() - DAY, file: "CitizenFX_log_2026-12-04T214455.log", title: "Graphics driver crash (NVIDIA)", detail: "The NVIDIA driver stopped responding mid-game.", fixes: ["Update the graphics driver (clean install).", "Undo any GPU overclock.", "Turn off ReShade or ENB in Mod sets to test."], evidence: "[ 8812345] [b3095_GTAProcess] MainThrd/ Crash in nvwgf2umx.dll+0x8a2f10" },
          { when: now() - DAY * 4, file: "CitizenFX_log_2026-12-01T193012.log", title: "Ran out of memory", detail: "GTA ran out of memory, often with heavy car packs or many apps open.", fixes: ["Close browsers and launchers before playing (a game profile can do it).", "Turn off big car or texture packs in Mod sets.", "Make sure Windows manages the page file automatically."], evidence: "ERR_MEM_EMBEDDEDALLOC_ALLOC: Failed to allocate 2048 bytes" },
          { when: now() - DAY * 6, file: "CitizenFX_log_2026-11-29T225501.log", title: "Connection dropped (not a crash)", detail: "The game lost its connection to the server.", fixes: ["Check Network for ping spikes or packet loss.", "Use a cable instead of Wi-Fi if you can."], evidence: "Server->client connection timed out. Last seen 15204 msec ago." },
        ],
      };
    },
    async fixPlan() {
      await wait(150);
      return ["FiveM.exe", "FiveM_b3095_GTAProcess.exe", "RockstarService.exe", "SocialClubHelper.exe"];
    },
    async fixClose() {
      await wait(1500);
      return 4;
    },
    async gta() {
      await wait(200);
      const v = (pairs: [string, string][]) => pairs;
      return {
        files: [
          { which: "fivem" as const, label: "FiveM", path: "C:\\Users\\Ray\\AppData\\Roaming\\CitizenFX\\gta5_settings.xml" },
          { which: "gta" as const, label: "GTA V", path: "C:\\Users\\Ray\\Documents\\Rockstar Games\\GTA V\\settings.xml" },
        ],
        pending: null,
        current: gtaCurrent,
        hasBackup: gtaCurrent !== "balanced",
        gameRunning: false,
        keep: gtaKeep,
        presets: [
          { id: "all-normal", name: "All normal", blurb: "Every graphics option on Normal, motion blur off. Clean and steady for RP.", values: v([["TextureQuality", "0"], ["ShadowQuality", "1"], ["MotionBlurStrength", "0.000000"]]) },
          { id: "max-fps", name: "Max FPS", blurb: "Lowest load. For busy RP scenes and older PCs.", values: v([["TextureQuality", "1"], ["ShadowQuality", "1"], ["MSAA", "0"], ["LodScale", "0.700000"]]) },
          { id: "balanced", name: "Balanced", blurb: "Looks good, stays smooth. The safe default.", values: v([["TextureQuality", "2"], ["ShadowQuality", "2"], ["MSAA", "0"], ["LodScale", "0.850000"]]) },
          { id: "pretty", name: "Pretty", blurb: "High everything for screenshots and strong PCs.", values: v([["TextureQuality", "2"], ["ShadowQuality", "3"], ["MSAA", "2"], ["LodScale", "1.000000"]]) },
        ],
      };
    },
    async gtaApply(preset) {
      await wait(300);
      gtaCurrent = preset;
      return { changed: 17, files: 2, queued: false };
    },
    async gtaRestore() {
      await wait(200);
      gtaCurrent = "balanced";
    },
    async gtaKeep(preset) {
      await wait(200);
      gtaKeep = preset;
      if (preset) gtaCurrent = preset;
    },
    async stats() {
      await wait(60);
      const cores = Array.from({ length: 16 }, (_, i) => (i === 3 ? jiggle(78, 15) : jiggle(30, 25)));
      const cpu = cores.reduce((a, b) => a + b, 0) / cores.length;
      const gpu: T.GpuLive = { name: "NVIDIA GeForce RTX 4070", driver: "560.94", usage: jiggle(93, 6), temp: jiggle(71, 3), vramUsed: jiggle(9.1, 0.4) * 1024 ** 3, vramTotal: 12 * 1024 ** 3, powerWatts: jiggle(186, 10), clockMhz: Math.round(jiggle(2730, 40)), fan: jiggle(54, 4) };
      const point: T.StatsPoint = { at: now(), cpu, gpu: gpu.usage, cpuTemp: jiggle(63, 3), gpuTemp: gpu.temp, ram: 47 };
      history.push(point);
      if (history.length > 300) history.shift();
      return {
        at: now(),
        cpuName: "AMD Ryzen 7 7800X3D 8-Core Processor",
        cpu,
        cores,
        cpuMhz: Math.round(jiggle(4850, 100)),
        cpuTemp: point.cpuTemp,
        temps: [{ label: "CPU Package", celsius: point.cpuTemp ?? 0 }],
        ramUsed: 15.2 * GB,
        ramTotal: 32 * GB,
        swapUsed: 0.4 * GB,
        swapTotal: 4 * GB,
        uptimeSecs: 3 * 3600 + 1240,
        gpu,
        disks: [
          { mount: "C:\\", name: "Windows", total: 500 * GB, free: 171 * GB },
          { mount: "D:\\", name: "Games", total: 2000 * GB, free: 1147 * GB },
        ],
        topCpu: procs().sort((a, b) => b.cpu - a.cpu),
        topMemory: procs().sort((a, b) => b.memory - a.memory),
        processCount: 312,
      };
    },
    async statsHistory() {
      return history.slice();
    },
    async bottleneck() {
      await wait(100);
      return [{ kind: "gpu", title: "Your graphics card is the limit", detail: "GPU at 94% while the CPU has room. That's normal and means the GPU is fully used.", fix: "For more FPS lower resolution scaling, MSAA or shadows; everything else matters less." }];
    },
    async gpuCards() {
      await wait(500);
      return [{ info: { name: "NVIDIA GeForce RTX 4070", driverVersion: "32.0.15.6094", driverDate: now() - DAY * 210 }, friendlyVersion: "560.94", advice: "Your graphics driver is about 7 months old. New drivers often fix FiveM crashes and add FPS." }];
    },
    async endProcess(pid, name) {
      await wait(200);
      if (["dwm.exe", "svchost.exe", "bpz-hub.exe"].includes(name.toLowerCase())) throw new Error(`${name} is part of Windows, so Wain Hub won't close it.`);
      void pid;
    },
    async connection() {
      await wait(600);
      const eth: T.Adapter = { name: "Ethernet", description: "Realtek PCIe 2.5GbE Family Controller", kind: "Ethernet", mac: "00-11-22-33-44-55", ipv4: ["192.168.1.50"], ipv6: [], gateway: ["192.168.1.1"], dns: ["192.168.1.1", "1.1.1.1"], dhcp: true, connected: true };
      return { adapters: [eth], active: eth, wifi: null, tip: null };
    },
    async speedTest(onProgress) {
      for (let i = 0; i < 12; i++) {
        await wait(60);
        onProgress({ phase: "ping", value: jiggle(11, 2), done: (0.1 * (i + 1)) / 12 });
      }
      for (let i = 0; i < 40; i++) {
        await wait(110);
        onProgress({ phase: "download", value: jiggle(92, 8) * Math.min(1, (i + 4) / 12), done: 0.1 + 0.5 * (i / 40) });
      }
      for (let i = 0; i < 30; i++) {
        await wait(110);
        onProgress({ phase: "upload", value: jiggle(19, 2) * Math.min(1, (i + 3) / 8), done: 0.6 + 0.4 * (i / 30) });
      }
      const r: T.SpeedResult = { at: now(), downloadMbps: jiggle(92, 6), uploadMbps: jiggle(19, 1.5), pingMs: jiggle(11, 1.5), jitterMs: jiggle(2, 1), server: "Cloudflare SYD" };
      speedHistory.unshift(r);
      return r;
    },
    async cancelSpeed() {},
    async speedHistory() {
      await wait(100);
      return speedHistory.slice();
    },
    async pings() {
      await wait(150);
      const targets: T.Target[] = [...(settings.serverCode ? [{ name: settings.serverName ?? "Your server", address: "203.0.113.9:30120" }] : []), ...settings.pingTargets];
      return targets.map((target, i) => {
        if (!pingSets.has(target.address)) pingSets.set(target.address, pingHistory([28, 9, 14][i] ?? 20));
        const history = pingSets.get(target.address)!;
        const ok = history.slice(-20).map(([, p]) => p).filter((p): p is number => p !== null);
        const avg = ok.reduce((a, b) => a + b, 0) / Math.max(1, ok.length);
        return { target, history, last: history[history.length - 1]?.[1] ?? null, stats: { avg, min: Math.min(...ok), jitter: 2.4 + i, loss: 0.05 } };
      });
    },
    async setTargets(targets) {
      settings.pingTargets = targets;
    },
    async trace(host, onHop) {
      const hops: T.Hop[] = [
        { n: 1, address: "192.168.1.1", times: [0.5, 0.5, 0.5], avg: 0.5, zone: "router" },
        { n: 2, address: "100.64.0.1", times: [8, 9, 8], avg: 8.3, zone: "isp" },
        { n: 3, address: "198.51.100.1", times: [10, null, 11], avg: 10.5, zone: "isp" },
        { n: 4, address: null, times: [null, null, null], avg: null, zone: "hidden" },
        { n: 5, address: "198.51.100.77", times: [14, 13, 14], avg: 13.7, zone: "internet" },
        { n: 6, address: host.split(":")[0] ?? host, times: [28, 27, 29], avg: 28, zone: "server" },
      ];
      for (const h of hops) {
        await wait(450);
        onHop(h);
      }
      return { host, hops, breakdown: { homeMs: 0.5, ispMs: 10, internetMs: 17.5, totalMs: 28, verdict: "Your connection looks healthy: home 1 ms, provider 10 ms, the rest is distance. Nothing to fix at home." } };
    },
    async audioDevices() {
      await wait(120);
      return structuredClone(devices);
    },
    async setDeviceVolume(id, volume) {
      devices = devices.map((d) => (d.id === id ? { ...d, volume } : d));
    },
    async setDeviceMute(id, muted) {
      devices = devices.map((d) => (d.id === id ? { ...d, muted } : d));
    },
    async audioApps() {
      const talking = Math.sin(Date.now() / 1400) > 0.2;
      apps = apps.map((a) => ({
        ...a,
        peak: a.name === "Discord.exe" ? (talking ? jiggle(0.5, 0.4) : 0) : a.name === "chrome.exe" ? 0 : jiggle(0.35, 0.3),
        group: settings.smartMix.groups.find((g) => g.apps.some((x) => x.toLowerCase() === a.name.toLowerCase() || (x.startsWith("fivem_") && a.name.toLowerCase().includes("gtaprocess"))))?.name ?? null,
      }));
      return structuredClone(apps);
    },
    async setAppVolume(pid, volume) {
      apps = apps.map((a) => (a.pid === pid ? { ...a, volume } : a));
    },
    async setAppMute(pid, muted) {
      apps = apps.map((a) => (a.pid === pid ? { ...a, muted } : a));
    },
    async micStatus() {
      await wait(200);
      return {
        apoInstalled: true,
        presetApplied: micApplied,
        vbCable: false,
        micName: "Microphone (Arctis Nova 7)",
        configurator: "C:\\Program Files\\EqualizerAPO\\Configurator.exe",
        nextStep: micApplied ? "Done. Test it in Discord's voice settings. If it sounds off, make sure your mic is ticked in the APO Configurator." : "Apply the Wain mic preset. Windows will ask for permission once.",
      };
    },
    async micApply(_name, remove) {
      await wait(800);
      micApplied = !remove;
    },
    async audioOpen() {},
    async startupApps() {
      await wait(500);
      return structuredClone(startup);
    },
    async setStartup(id, enabled) {
      await wait(250);
      startup = startup.map((a) => (a.id === id ? { ...a, enabled } : a));
    },
    async powerPlans() {
      await wait(200);
      return structuredClone(plans);
    },
    async setPower(guid) {
      await wait(200);
      plans = plans.map((p) => ({ ...p, active: p.guid === guid }));
    },
    async addUltimate() {
      await wait(400);
      if (!plans.some((p) => p.name.includes("Ultimate"))) plans = [...plans, { guid: "d8a1b0c2-0000-4000-8000-000000000001", name: "Ultimate Performance", active: false }];
      return structuredClone(plans);
    },
  };
}

