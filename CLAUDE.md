# Wain Hub (repo bpz-hub, was BPZ Hub): notes for Claude

(The vault folder is still `Projects/BPZ Hub/`; the app was renamed, the folder wasn't.)

## Before any work
1. Read Ray's Obsidian vault **"bpz claude"** first (on the Mac: `~/Desktop/bpz claude`; on the PC: wherever it's synced). Start with `Start Here.md` and follow its rules, then `Preferences/UI Style.md`, `Preferences/Standards.md`, `Preferences/How I Work.md`, `Projects/BPZ Hub/BPZ Hub.md` and the newest note in `Projects/BPZ Hub/Sessions/`.
2. Follow `Preferences/Standards.md` (fast and light, safe by default with preview + undo, admin only when needed, typed everywhere, tests for logic, every Windows path checked on the real PC).

## Before finishing
Update the vault: decisions in `Projects/BPZ Hub/Decisions.md`, fixed bugs in `Projects/BPZ Hub/Fixes/`, today's note in `Projects/BPZ Hub/Sessions/`, and "Where we're up to" in `BPZ Hub.md`. Never put passwords, keys, IPs or personal info in the vault.

## Project map
| Path | What |
| --- | --- |
| `crates/storage/` | Space Finder engine (plain Rust, tested anywhere): `scan.rs` folder sizes, `rules.rs` + `rules/cleanup_rules.json` quick wins, `recycle/` advanced Recycle Bin, `dupes.rs`, `snapshot.rs` (what grew), `restore_bin.rs` (24 h undo), `safety.rs` (the only place that decides what may be touched), `win.rs` (the few Windows API calls). |
| `crates/hub/` (`bpz-core`) | Engine for everything else, plain Rust with tests: `apps/` (winget installer + checked catalog), `games/` (Steam vdf, Epic, pick, profiles, weekly wrap), `fivem/` (server list, restart watch, crew, week, mods, crash doctor, GTA presets), `stats/` (live, nvidia-smi, bottleneck), `net/` (speed, ping, ipconfig/netsh, tracert), `optimize/` (startup, power, tweaks with undo), `net/dns.rs` (DNS benchmark), `audio/` (Core Audio in `win.rs`, Smart Mix, mic), `reg.rs`, `process.rs` (protected list), `cmd.rs` (hidden console). |
| `src-tauri/` | Tauri 2 app. `src/space_finder/commands.rs` = `sf_*` commands; `src/admin_helper.rs` = elevated helper for admin-only clean-ups; `src/system.rs` = `sys_snapshot` for the status bar; `src/hub/` = commands for all other sections + `watcher.rs` (background: profiles, server polls, alerts, Smart Mix). |
| `src/app/` | App shell: `Shell.tsx` (layout + Ctrl shortcuts), `Sidebar`, `TitleBar` (frameless window), `StatusBar` (live CPU/RAM via `sys_snapshot`), `CommandPalette` (Ctrl K), `appStore.ts` (route, theme, sidebar; saved in localStorage), `routes.ts`. |
| `src/` | React + TypeScript (strict) + Tailwind 4. `features/<feature>/` one folder per feature; `components/` shared UI from the Figma design system; `styles/themes.css` theme tokens (Ice default). |
| `src/features/space-finder/mock.ts`, `src/features/hub/mock.ts` | Sample backends so the UI runs in a normal browser (`npm run dev`). `src/features/hub/api.ts` lists every hub command. |
| `.github/workflows/windows.yml` | Builds + tests on real Windows on every push, publishes the installer as release `latest`, and the log as release `ci-log` if it fails. |

## Checks
- After pushing: the Windows build must pass (check `https://api.github.com/repos/YahGoFile/bpz-hub/actions/runs`); if it fails, read `releases/download/ci-log/ci.log`.
- `cargo test --workspace` and `npm test` (unit tests)
- `npm run typecheck`
- `cargo check -p bpz-storage --features win-typecheck` type-checks the Windows-only code from a Mac/Linux.
- Real-app e2e (Linux): `npx tauri build --debug --no-bundle`, `python3 tests/e2e/make_fixture.py <dir>`, then export DISPLAY (Xvfb), BPZ_E2E=<dir>, LOCALAPPDATA=<dir>/local, TEMP=<dir>/temp, USERPROFILE=<dir>/home **before** starting tauri-driver (the app inherits its env), clear `~/.local/share/com.bpz.hub` (saved servers from an earlier run break step 0b), and run `tests/e2e/e2e_space_finder.py target/debug/bpz-hub`.
- UI changes: click through in `npm run dev`, then the built EXE on the PC.

## Rules learned
- Shared CSS classes (`.label-caps`, `.unit`) live in `@layer components`; `Card` drops its default padding/gap when given `p-*`/`gap-*`.
- Global CSS resets go in `@layer base`, or they beat Tailwind classes (see vault `Fixes/Global CSS beat Tailwind classes`).
- Drawers, dialogs and overlays render outside animated parents (React portal). See vault `Fixes/Panel trapped by page animation`.
- Cleanup rule paths in `cleanup_rules.json` must be checked on the real PC before they ship.
- New winget ids in `apps/catalog.rs` must exist in microsoft/winget-pkgs (check with a `--filter=tree:0` clone and `git ls-tree`).
- The app id stays `com.bpz.hub` so settings survive renames.
