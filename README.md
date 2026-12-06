# Wain Hub

Ray's Windows 11 gaming hub (Tauri 2 + Rust + React).

## Install (quickest)
Double-click **`Install Wain Hub.bat`**. It downloads the installer GitHub builds from the latest code and runs it: no Node, Rust or C++ tools, under a minute. Run it again any time to update; settings stay.

Every push to `main` is built and tested on a real Windows machine by GitHub (`.github/workflows/windows.yml`) and published as the [latest release](https://github.com/YahGoFile/bpz-hub/releases/tag/latest).

## The app
- Frameless window with its own title bar, sidebar (Ctrl 1 to 8, Ctrl , for Settings, Ctrl B compact), **Ctrl K** to search pages and run actions (join server, clear FiveM cache, speed test...).
- Live status bar: CPU, RAM, GPU and temperature, server ping, C: free.
- **Home**: live cards you can drag into your order (server, PC now, ping, drives, your week, quick actions) and **Get race-ready**.
- **Games**: **weekly wrap** picture to share in Discord; Steam and Epic library with cover art, playtime, last played, size; add any .exe; **Pick for me**; **game profiles** (power plan, close chosen apps, Smart Mix) applied when the game starts and undone when it closes.
- **FiveM**: pinned server card (players, ping, build, pure mode warning, JOIN), **restart watch** that learns restart times and can auto-join, **crew radar** with toasts, **your Metro week**, **mod sets** (turned-off mods move to `FiveM.app\wain-disabled`), **crash doctor**, **One-click fix**, **smart cache clean** (Undo 24 h), **GTA graphics presets** with backup, **best time to play** heatmap, **badges**, **mod backups**.
- **PC Stats**: CPU (per core), GPU (NVIDIA live via nvidia-smi), RAM, temperatures with graphs, top programs (Windows parts locked), graphics driver age, storage, **bottleneck detector**.
- **Network**: **DNS benchmark and switcher** (Cloudflare, Google, Quad9, back to automatic), Cloudflare speed test with history, connection details (all DNS servers), Wi-Fi tip, **ping monitor** with spike toasts, **lag finder** (route breakdown home / provider / distance).
- **Audio**: every output and mic, per-app volume with live meters, **Smart Mix** (priority groups duck lower ones), **mic cleanup** with Equalizer APO.
- **Optimize**: Space Finder (below), **startup apps** with impact ratings (Task Manager's own switch), **power plans** (+ Ultimate Performance), **tweaks** (Game Mode, background recording off, mouse acceleration off, GPU scheduling, network throttling, and more, each with exact Undo), **weekly auto clean** (idle only), **Undo history**.
- **Apps**: universal installer on winget. Search every app in Microsoft's catalogue, a checked list of gaming apps, one-click **bundles** (FiveM ready, New gaming PC, Streamer kit, PC tuner), install queue with progress, installed apps, **Update all**, uninstall, install from a file.
- **Stream mode** (title bar): hides addresses, Wi-Fi name, player names and crew on screen.
- **Settings**: 7 themes (Ice, Redline, Vibrant, Toxic, Ember, Violet, Mono) + custom accent colour, alerts, what Get race-ready closes.
- One copy only: opening it again brings the window forward. Nothing is sent anywhere except speed tests, the FiveM server list and pings.

## Space Finder
See what's filling your drives without Windows' storage settings, and clear it safely.

- **Map**: a clickable treemap of any drive. Double-click a folder to go in.
- **Biggest files**, plus **big files not touched in a year**.
- **File types**: what kind of files use the space.
- **Quick wins**: known junk (FiveM server cache, temp files, shader caches, Discord/Chrome caches, old installers, driver leftovers…) with a preview. Everything goes to a **restore bin for 24 hours** first, so every clean-up has Undo. Admin-only clean-ups ask Windows for permission just for that part.
- **Recycle Bin**: every deleted item with where it came from and when; search, filter, restore single items, delete single items for good, or clear everything over a month old.
- **Duplicates**: same contents in two places (size → quick fingerprint → full BLAKE3 hash). Always keeps one copy.
- **What grew**: compares with the last scan ("Videos\Captures +8.4 GB since Sunday").

Never touched, whatever is picked: Windows, Program Files, ProgramData, FiveM's `game-storage`, drive roots, page/hibernate files, files a program has open.

## Building on the PC (only if you want to)
- `build.bat`: builds the installer locally (`target\release\bundle\nsis\`). Skips tests (GitHub runs them); `build.bat test` runs them too.
- `dev.bat`: runs the app with live reload.

Both check for Node.js, Rust and the C++ build tools and offer to install anything missing with winget. Only the C++ parts Rust needs are installed (about 5-10 min), Rust uses its minimal profile, and builds use thin LTO, so a first build is roughly 4-8 minutes and later ones about a minute.

## Anywhere (Mac too)
```
npm install
npm run dev          # the whole app in the browser with sample data
npm test             # front-end unit tests
cargo test --workspace
cargo check -p bpz-storage --features win-typecheck   # type-checks the Windows-only code
```

`tests/e2e/e2e_space_finder.py` drives the real built app (Linux, tauri-driver + WebKitWebDriver) through the shell (shortcuts, search, themes), Quick wins with Undo history, duplicates, a scan and the map, checking the results on disk.

## Still to check on the real PC
- Every path in `crates/storage/rules/cleanup_rules.json` exists where expected (Standards: paths are checked on the PC, not guessed).
- Scan speed and memory on C: and D:.
- Recycle Bin restore/delete against Explorer's own view, and the admin helper's permission prompt.
- Title bar: dragging, double-click to maximise, Windows snap, and the window shadow.
- FiveM: the server list lookup for Metro's join code, mod moving with FiveM closed, crash doctor on real logs, GTA settings.xml location.
- Audio: device and app volumes, Smart Mix ducking Discord over GTA, the mic preset in Equalizer APO.
- Startup apps for "All users" (admin prompt), power plan switching, game profiles undoing on game close.
