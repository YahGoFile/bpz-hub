//! Running programs: list, find, and close politely.

use crate::cmd;
use crate::error::{HubError, Result};
use serde::Serialize;
use std::path::{Path, PathBuf};
use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};

/// Windows parts that must never be closed from Wain Hub.
pub const PROTECTED: &[&str] = &[
    "system", "registry", "idle", "system idle process", "smss.exe", "csrss.exe", "wininit.exe", "services.exe",
    "lsass.exe", "lsaiso.exe", "svchost.exe", "winlogon.exe", "dwm.exe", "explorer.exe", "fontdrvhost.exe",
    "sihost.exe", "audiodg.exe", "msmpeng.exe", "securityhealthservice.exe", "memory compression", "ctfmon.exe",
    "taskhostw.exe", "runtimebroker.exe", "spoolsv.exe", "wudfhost.exe", "conhost.exe", "bpz-hub.exe", "wain hub.exe", "wain-hub.exe",
];

pub fn is_protected(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    PROTECTED.contains(&lower.as_str())
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProcInfo {
    pub pid: u32,
    pub name: String,
    pub exe: Option<PathBuf>,
    pub cpu: f32,
    pub memory: u64,
    pub protected: bool,
}

/// Processes with name and exe path (CPU needs two refreshes; see `stats`).
pub fn list(system: &mut System) -> Vec<ProcInfo> {
    system.refresh_processes_specifics(
        ProcessesToUpdate::All,
        true,
        ProcessRefreshKind::nothing().with_cpu().with_memory().with_exe(UpdateKind::OnlyIfNotSet),
    );
    let cores = system.cpus().len().max(1) as f32;
    system
        .processes()
        .values()
        .map(|p| {
            let name = p.name().to_string_lossy().to_string();
            ProcInfo {
                pid: p.pid().as_u32(),
                protected: is_protected(&name),
                name,
                exe: p.exe().map(Path::to_path_buf),
                cpu: p.cpu_usage() / cores,
                memory: p.memory(),
            }
        })
        .collect()
}

/// Is anything running from inside this folder (a game's install folder)?
pub fn running_from(procs: &[ProcInfo], folder: &Path) -> Option<ProcInfo> {
    let folder = lower(folder);
    if folder.len() < 4 {
        return None;
    }
    procs.iter().find(|p| p.exe.as_deref().map(lower).is_some_and(|exe| exe.starts_with(&folder))).cloned()
}

pub fn running_named<'a>(procs: &'a [ProcInfo], names: &[&str]) -> Vec<&'a ProcInfo> {
    procs.iter().filter(|p| names.iter().any(|n| p.name.eq_ignore_ascii_case(n))).collect()
}

fn lower(path: &Path) -> String {
    path.to_string_lossy().replace('/', "\\").to_ascii_lowercase()
}

/// Asks a program to close (like clicking its X). `force` ends it outright.
pub fn close(name_or_pid: &str, force: bool) -> Result<()> {
    if is_protected(name_or_pid) {
        return Err(HubError::msg(format!("{name_or_pid} is part of Windows, so Wain Hub won't close it.")));
    }
    let by_pid = name_or_pid.chars().all(|c| c.is_ascii_digit());
    let mut args = vec![if by_pid { "/PID" } else { "/IM" }, name_or_pid, "/T"];
    if force {
        args.push("/F");
    }
    cmd::run("taskkill", &args).map(|_| ())
}

/// Starts a program or opens a link (steam://, fivem://) the way Explorer would.
pub fn open(target: &str) -> Result<()> {
    #[cfg(windows)]
    {
        shell_open(target)
    }
    #[cfg(not(windows))]
    {
        let _ = target;
        Err(HubError::WindowsOnly)
    }
}

/// Explorer's full path (so a stray explorer.exe elsewhere on PATH can't be picked up).
pub fn explorer_path() -> PathBuf {
    let windir = std::env::var_os("WINDIR").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(r"C:\Windows"));
    windir.join("explorer.exe")
}

/// The command `open_via_explorer` runs: explorer.exe with the target as its only argument.
pub fn explorer_command(target: &str) -> Result<(PathBuf, String)> {
    let t = target.trim();
    if t.is_empty() || t.contains('"') || t.contains('\n') {
        return Err(HubError::msg("That link can't be opened."));
    }
    Ok((explorer_path(), t.to_string()))
}

/// Starts something exactly as if it had been double-clicked in Explorer, so the new
/// program's parent is explorer.exe. FiveM refuses to start when its parent is any other
/// app ("should be launched directly from the shell or a web browser"), which is what
/// happened when Wain Hub opened fivem:// links itself.
pub fn open_via_explorer(target: &str) -> Result<()> {
    let (exe, arg) = explorer_command(target)?;
    #[cfg(windows)]
    {
        // explorer.exe hands the link to the running shell and exits (often with code 1), so
        // only a failure to start it at all is an error.
        std::process::Command::new(&exe).arg(&arg).spawn().map(|_| ()).map_err(|e| HubError::msg(format!("Windows couldn't open {arg}: {e}")))
    }
    #[cfg(not(windows))]
    {
        let _ = (exe, arg);
        Err(HubError::WindowsOnly)
    }
}

#[cfg(any(windows, feature = "win-typecheck"))]
#[cfg_attr(not(windows), allow(dead_code))]
fn shell_open(target: &str) -> Result<()> {
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
    let wide = |s: &str| s.encode_utf16().chain(Some(0)).collect::<Vec<u16>>();
    let verb = wide("open");
    let file = wide(target);
    // SAFETY: all strings are NUL-terminated and live for the call.
    let result = unsafe {
        ShellExecuteW(std::ptr::null_mut(), verb.as_ptr(), file.as_ptr(), std::ptr::null(), std::ptr::null(), SW_SHOWNORMAL)
    };
    if result as isize > 32 {
        Ok(())
    } else {
        Err(HubError::msg(format!("Windows couldn't open {target}.")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fivem_links_go_through_explorer() {
        let (exe, arg) = explorer_command(" fivem://connect/cfx.re/join/qp8k4m ").unwrap();
        assert!(exe.to_string_lossy().to_ascii_lowercase().ends_with("explorer.exe"));
        assert_eq!(arg, "fivem://connect/cfx.re/join/qp8k4m");
        assert!(explorer_command("").is_err());
        assert!(explorer_command("fivem://x\" & calc").is_err());
    }

    fn proc(name: &str, exe: &str) -> ProcInfo {
        ProcInfo { pid: 1, name: name.into(), exe: Some(exe.into()), cpu: 0.0, memory: 0, protected: false }
    }

    #[test]
    fn protects_windows_parts() {
        assert!(is_protected("SVCHOST.EXE"));
        assert!(!is_protected("Discord.exe"));
        assert!(close("lsass.exe", true).is_err());
    }

    #[test]
    fn finds_game_by_folder_any_case() {
        let procs = vec![proc("a.exe", "C:\\Windows\\a.exe"), proc("GTA5.exe", "D:\\SteamLibrary\\steamapps\\common\\Grand Theft Auto V\\GTA5.exe")];
        let hit = running_from(&procs, Path::new("d:\\steamlibrary\\steamapps\\common\\grand theft auto v"));
        assert_eq!(hit.unwrap().name, "GTA5.exe");
        assert!(running_from(&procs, Path::new("C:\\")).is_none(), "drive roots never match");
    }
}
