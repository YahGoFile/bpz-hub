//! Crash doctor: reads FiveM's logs and names the crash in plain English with
//! known fixes. Best effort: unknown crashes get the general fixes.

use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct CrashReport {
    pub when: i64,
    pub file: PathBuf,
    pub title: String,
    pub detail: String,
    pub fixes: Vec<String>,
    /// The log line that gave it away.
    pub evidence: String,
}

struct Known {
    needles: &'static [&'static str],
    title: &'static str,
    detail: &'static str,
    fixes: &'static [&'static str],
}

const KNOWN: &[Known] = &[
    Known { needles: &["nvwgf2umx", "nvlddmkm", "nvoglv64"], title: "Graphics driver crash (NVIDIA)", detail: "The NVIDIA driver stopped responding mid-game.", fixes: &["Update the graphics driver (clean install).", "Undo any GPU overclock.", "Turn off ReShade or ENB in Mod sets to test."] },
    Known { needles: &["atidxx64", "amdxx64", "amdkmdag", "atiumd"], title: "Graphics driver crash (AMD)", detail: "The AMD driver stopped responding mid-game.", fixes: &["Update the AMD driver (factory reset option).", "Undo any GPU overclock or undervolt."] },
    Known { needles: &["err_gfx_d3d_init", "err_gfx_d3d_deferred_mem"], title: "Graphics couldn't start (ERR_GFX_D3D_INIT)", detail: "GTA couldn't set up DirectX. Usually ReShade, an overlay or an old driver.", fixes: &["Turn off ReShade (dxgi.dll in plugins) in Mod sets.", "Update the graphics driver.", "Set GTA to DirectX 11 with the Balanced preset."] },
    Known { needles: &["err_gfx_state"], title: "Graphics state error", detail: "Usually unstable graphics settings or an overclock.", fixes: &["Apply the Balanced GTA preset.", "Undo GPU overclocks."] },
    Known { needles: &["err_mem_embeddedalloc", "err_mem_multialloc", "out of memory", "outofmemory", "err_mem_"], title: "Ran out of memory", detail: "GTA ran out of memory, often with heavy car packs or many apps open.", fixes: &["Close browsers and launchers before playing (a game profile can do it).", "Turn off big car or texture packs in Mod sets.", "Make sure Windows manages the page file automatically."] },
    Known { needles: &["reshade", "dxgi.dll", "d3d11.dll"], title: "Crash in a graphics mod (ReShade)", detail: "The crash happened inside ReShade or a similar injected file.", fixes: &["Turn the ReShade plugin off in Mod sets and test.", "Update ReShade to the latest version."] },
    Known { needles: &["err_fil_pack", "could not load", "failed to load", "corrupted"], title: "A game or mod file is broken", detail: "A file FiveM tried to load is damaged or incompatible.", fixes: &["Turn off the newest mods in Mod sets.", "Clear the FiveM cache (Smart cache clean).", "Verify GTA V files in Steam or Epic."] },
    Known { needles: &["couldn't load game process", "gta5.exe not found", "game executable"], title: "FiveM couldn't start GTA", detail: "FiveM couldn't find or start the game files.", fixes: &["Verify GTA V files in Steam or Epic.", "Use One-click fix, then launch again."] },
    Known { needles: &["rockstar games launcher", "waiting on the rockstar", "social club", "ros:", "rgl"], title: "Stuck on the Rockstar launcher", detail: "FiveM got stuck waiting for Rockstar's launcher.", fixes: &["Use One-click fix (closes Rockstar's launcher and FiveM, clears cache, relaunches).", "Sign in to the Rockstar Games Launcher once on its own."] },
    Known { needles: &["server->client connection timed out", "connection timed out", "connection failed", "lost connection"], title: "Connection dropped (not a crash)", detail: "The game lost its connection to the server.", fixes: &["Check Network for ping spikes or packet loss.", "Use a cable instead of Wi-Fi if you can."] },
    Known { needles: &["dropped:", "kicked", "you were banned"], title: "Kicked by the server (not a crash)", detail: "The server ended the connection.", fixes: &["Read the server's message in the log line below.", "Ask the server's staff if it keeps happening."] },
];

/// Specific on purpose: every FiveM log mentions its crash reporter, which is not a crash.
const CRASH_MARKERS: &[&str] = &["crash in", "crashed", "crash signature", "crash:", "unhandled exception", "fatal error", "exception code", "err_gfx", "err_mem", "err_fil", "timed out", "dropped:", "kicked", "out of memory"];

/// Looks at one log's text. None = this session ended normally.
pub fn diagnose(text: &str) -> Option<(String, String, Vec<String>, String)> {
    let lower = text.to_lowercase();
    if !CRASH_MARKERS.iter().any(|m| lower.contains(m)) {
        return None;
    }
    let line_with = |needle: &str| {
        text.lines().find(|l| l.to_lowercase().contains(needle)).map(|l| l.trim().chars().take(240).collect::<String>()).unwrap_or_default()
    };
    for k in KNOWN {
        if let Some(n) = k.needles.iter().find(|n| lower.contains(*n)) {
            return Some((k.title.into(), k.detail.into(), k.fixes.iter().map(|f| f.to_string()).collect(), line_with(n)));
        }
    }
    let evidence = CRASH_MARKERS.iter().map(|m| line_with(m)).find(|l| !l.is_empty()).unwrap_or_default();
    Some((
        "FiveM crashed".into(),
        "Not one of the known crashes. These fixes solve most crashes.".into(),
        vec!["Clear the FiveM cache (Smart cache clean).".into(), "Turn off recently added mods.".into(), "Update the graphics driver.".into()],
        evidence,
    ))
}

/// Newest logs first (FiveM.app\logs), plus how many crash dumps are lying around.
pub fn scan(app: &Path, limit: usize) -> (Vec<CrashReport>, usize, u64) {
    let mut logs: Vec<(i64, PathBuf)> = fs::read_dir(app.join("logs"))
        .map(|e| {
            e.flatten()
                .filter(|e| e.path().extension().is_some_and(|x| x.eq_ignore_ascii_case("log")))
                .map(|e| (super::mods::list_modified(&e.path()), e.path()))
                .collect()
        })
        .unwrap_or_default();
    logs.sort_by_key(|l| std::cmp::Reverse(l.0));
    let mut reports = Vec::new();
    for (when, path) in logs.into_iter().take(limit * 3) {
        let Ok(bytes) = fs::read(&path) else { continue };
        let text = String::from_utf8_lossy(&bytes);
        // The end of the log is what matters; big logs are trimmed to the last 256 KB.
        let tail = if text.len() > 256 * 1024 { &text[text.len() - 256 * 1024..] } else { &text[..] };
        if let Some((title, detail, fixes, evidence)) = diagnose(tail) {
            reports.push(CrashReport { when, file: path, title, detail, fixes, evidence });
            if reports.len() >= limit {
                break;
            }
        }
    }
    let (dumps, dump_bytes) = fs::read_dir(app.join("crashes"))
        .map(|e| e.flatten().filter_map(|e| e.metadata().ok()).filter(|m| m.is_file()).fold((0, 0), |(n, b), m| (n + 1, b + m.len())))
        .unwrap_or((0, 0));
    (reports, dumps, dump_bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_known_crashes() {
        let nv = "[  1234] [b3095_GTAProcess]  MainThrd/ Crash in nvwgf2umx.dll+1A2B3C\n";
        assert_eq!(diagnose(nv).unwrap().0, "Graphics driver crash (NVIDIA)");
        assert!(diagnose(nv).unwrap().3.contains("nvwgf2umx"));
        assert_eq!(diagnose("fatal: ERR_MEM_EMBEDDEDALLOC_ALLOC").unwrap().0, "Ran out of memory");
        assert_eq!(diagnose("Server->client connection timed out. Last seen 15000 msec ago.").unwrap().0, "Connection dropped (not a crash)");
        assert_eq!(diagnose("Unhandled exception at 0x0000").unwrap().0, "FiveM crashed");
        assert!(diagnose("Loaded resource x\nInitializing crashometry\nDisconnected normally").is_none());
    }

    #[test]
    fn scans_logs_newest_first() {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir_all(dir.path().join("logs")).unwrap();
        fs::create_dir_all(dir.path().join("crashes")).unwrap();
        fs::write(dir.path().join("logs/CitizenFX_log_1.log"), "all good").unwrap();
        fs::write(dir.path().join("logs/CitizenFX_log_2.log"), "Crash: ERR_GFX_D3D_INIT").unwrap();
        fs::write(dir.path().join("crashes/a.dmp"), vec![0u8; 1000]).unwrap();
        let (reports, dumps, bytes) = scan(dir.path(), 5);
        assert_eq!(reports.len(), 1);
        assert!(reports[0].title.contains("D3D_INIT"));
        assert_eq!((dumps, bytes), (1, 1000));
    }
}
