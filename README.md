# BPZ Hub

Ray's Windows 11 gaming hub (Tauri 2 + Rust + React).

## The app
- Frameless window with its own title bar, a sidebar (Ctrl 1 to 7, Ctrl , for Settings, Ctrl B to make it compact) and **Ctrl K** to search pages and actions.
- Live status bar: real CPU, RAM and C: free space.
- **Home**: drives at a glance and quick actions. **Settings**: Ice, Redline or Mono theme.
- **Optimize**: Space Finder (below) and **Undo history**, a list of everything BPZ Hub changed with Undo for clean-ups (24 h).
- Games, FiveM, PC Stats, Network and Audio show what's coming next; they're built one at a time.
- Only one copy runs: opening it again brings the window to the front.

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

## On the Windows PC
Double-click:
- `build.bat`: builds the installer (ends up in `target\release\bundle\nsis\`).
- `dev.bat`: runs the app with live reload.

Both first check for Node.js, Rust and Microsoft's C++ Build Tools. If any are missing they offer to install them with winget (press Y), then carry on. The first install and the first build take a while (C++ tools 10-20 min, first compile 5-15 min); after that it's quick.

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
