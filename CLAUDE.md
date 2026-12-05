# BPZ Hub: notes for Claude

## Before any work
1. Read Ray's Obsidian vault **"bpz claude"** first (on the Mac: `~/Desktop/bpz claude`; on the PC: wherever it's synced). Start with `Start Here.md` and follow its rules, then `Preferences/UI Style.md`, `Preferences/Standards.md`, `Preferences/How I Work.md`, `Projects/BPZ Hub/BPZ Hub.md` and the newest note in `Projects/BPZ Hub/Sessions/`.
2. Follow `Preferences/Standards.md` (fast and light, safe by default with preview + undo, admin only when needed, typed everywhere, tests for logic, every Windows path checked on the real PC).

## Before finishing
Update the vault: decisions in `Projects/BPZ Hub/Decisions.md`, fixed bugs in `Projects/BPZ Hub/Fixes/`, today's note in `Projects/BPZ Hub/Sessions/`, and "Where we're up to" in `BPZ Hub.md`. Never put passwords, keys, IPs or personal info in the vault.

## Project map
| Path | What |
| --- | --- |
| `crates/storage/` | Space Finder engine (plain Rust, tested anywhere): `scan.rs` folder sizes, `rules.rs` + `rules/cleanup_rules.json` quick wins, `recycle/` advanced Recycle Bin, `dupes.rs`, `snapshot.rs` (what grew), `restore_bin.rs` (24 h undo), `safety.rs` (the only place that decides what may be touched), `win.rs` (the few Windows API calls). |
| `src-tauri/` | Tauri 2 app. `src/space_finder/commands.rs` = `sf_*` commands; `src/admin_helper.rs` = elevated helper for admin-only clean-ups; `src/system.rs` = `sys_snapshot` for the status bar. |
| `src/app/` | App shell: `Shell.tsx` (layout + Ctrl shortcuts), `Sidebar`, `TitleBar` (frameless window), `StatusBar` (live CPU/RAM via `sys_snapshot`), `CommandPalette` (Ctrl K), `appStore.ts` (route, theme, sidebar; saved in localStorage), `routes.ts`. |
| `src/` | React + TypeScript (strict) + Tailwind 4. `features/<feature>/` one folder per feature; `components/` shared UI from the Figma design system; `styles/themes.css` theme tokens (Ice default). |
| `src/features/space-finder/mock.ts` | Sample backend so the UI runs in a normal browser (`npm run dev`). |

## Checks
- `cargo test --workspace` and `npm test` (unit tests)
- `npm run typecheck`
- `cargo check -p bpz-storage --features win-typecheck` type-checks the Windows-only code from a Mac/Linux.
- Real-app e2e (Linux): `python3 tests/e2e/make_fixture.py <new dir>`, then run `tests/e2e/e2e_space_finder.py` under tauri-driver with BPZ_E2E, LOCALAPPDATA, TEMP, USERPROFILE pointing into that dir.
- UI changes: click through in `npm run dev`, then the built EXE on the PC.

## Rules learned
- Global CSS resets go in `@layer base`, or they beat Tailwind classes (see vault `Fixes/Global CSS beat Tailwind classes`).
- Drawers, dialogs and overlays render outside animated parents (React portal). See vault `Fixes/Panel trapped by page animation`.
- Cleanup rule paths in `cleanup_rules.json` must be checked on the real PC before they ship.
