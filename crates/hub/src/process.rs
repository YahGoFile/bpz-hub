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

/// Helpers that live in a game's folder but aren't the game (boosting them helps nothing).
const NOT_THE_GAME: &[&str] = &["launcher", "crash", "report", "easyanticheat", "eac", "battleye", "beservice", "helper", "updater", "setup", "unins", "redist", "vc_", "dxsetup", "webhelper", "overlay"];

/// The processes that are really the game: by exact name, or big (300 MB+)
/// programs running from the game's folder. Never Windows parts.
pub fn game_processes<'a>(procs: &'a [ProcInfo], folder: Option<&Path>, names: &[&str]) -> Vec<&'a ProcInfo> {
    let folder = folder.map(lower).filter(|f| f.len() >= 4);
    procs
        .iter()
        .filter(|p| !p.protected)
        .filter(|p| {
            let n = p.name.to_ascii_lowercase();
            if names.iter().any(|x| n == *x) {
                return true;
            }
            let from_folder = folder.as_ref().is_some_and(|f| p.exe.as_deref().map(lower).is_some_and(|exe| exe.starts_with(f.as_str())));
            from_folder && p.memory >= 300 * 1024 * 1024 && !NOT_THE_GAME.iter().any(|x| n.contains(x))
        })
        .collect()
}

/// How far to raise a game. High on 6+ cores; Above normal on smaller CPUs so
/// Discord, audio and the mouse never get starved. Never Realtime.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Boost {
    High,
    AboveNormal,
}

pub fn boost_for(cores: usize) -> Boost {
    if cores >= 6 { Boost::High } else { Boost::AboveNormal }
}

/// Raises a running game's priority, only if it's still on Normal (so it never
/// fights another tool or a choice Ray made). Returns true if it changed.
/// Ends by itself when the game closes.
pub fn raise_priority(pid: u32, boost: Boost) -> Result<bool> {
    #[cfg(windows)]
    {
        set_priority(pid, boost)
    }
    #[cfg(not(windows))]
    {
        let _ = (pid, boost);
        Err(HubError::WindowsOnly)
    }
}

#[cfg(any(windows, feature = "win-typecheck"))]
#[cfg_attr(not(windows), allow(dead_code))]
fn set_priority(pid: u32, boost: Boost) -> Result<bool> {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::{
        ABOVE_NORMAL_PRIORITY_CLASS, GetPriorityClass, HIGH_PRIORITY_CLASS, NORMAL_PRIORITY_CLASS, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SET_INFORMATION, SetPriorityClass,
    };
    // SAFETY: plain Win32 calls on a handle we open and close here.
    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SET_INFORMATION, 0, pid);
        if handle.is_null() {
            return Err(HubError::msg("Windows wouldn't let Wain Hub change that game's priority."));
        }
        let current = GetPriorityClass(handle);
        let changed = if current == NORMAL_PRIORITY_CLASS {
            let class = match boost {
                Boost::High => HIGH_PRIORITY_CLASS,
                Boost::AboveNormal => ABOVE_NORMAL_PRIORITY_CLASS,
            };
            SetPriorityClass(handle, class) != 0
        } else {
            false
        };
        CloseHandle(handle);
        Ok(changed)
    }
}

const GPU_PREFS: &str = r"HKCU\Software\Microsoft\DirectX\UserGpuPreferences";

/// Windows' "Graphics settings > High performance" for one game. Only set when
/// Ray hasn't chosen anything for it already. Returns true if it was set.
pub fn prefer_fast_gpu(exe: &Path) -> Result<bool> {
    let name = exe.to_string_lossy().to_string();
    if crate::reg::value(GPU_PREFS, &name).is_some() {
        return Ok(false);
    }
    crate::reg::set_string(GPU_PREFS, &name, "GpuPreference=2;").map(|_| true)
}

/// Undoes `prefer_fast_gpu` (only for exes Wain Hub set).
pub fn forget_gpu_preference(exe: &str) -> Result<()> {
    crate::reg::delete_value(GPU_PREFS, exe)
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
    fn picks_the_real_game_not_its_helpers() {
        let big = 2 * 1024 * 1024 * 1024;
        let mut procs = vec![
            ProcInfo { memory: big, ..proc("FortniteClient-Win64-Shipping.exe", r"D:\Epic Games\Fortnite\FortniteGame\Binaries\Win64\FortniteClient-Win64-Shipping.exe") },
            ProcInfo { memory: big, ..proc("EasyAntiCheat_EOS.exe", r"D:\Epic Games\Fortnite\EasyAntiCheat\EasyAntiCheat_EOS.exe") },
            ProcInfo { memory: 20 * 1024 * 1024, ..proc("CrashReportClient.exe", r"D:\Epic Games\Fortnite\Engine\CrashReportClient.exe") },
            ProcInfo { memory: big, ..proc("chrome.exe", r"C:\Program Files\Google\Chrome\chrome.exe") },
            ProcInfo { memory: big, protected: true, ..proc("explorer.exe", r"C:\Windows\explorer.exe") },
            ProcInfo { memory: 10, ..proc("FiveM_b3095_GTAProcess.exe", r"C:\Users\R\AppData\Local\FiveM\FiveM_b3095_GTAProcess.exe") },
        ];
        let picked = game_processes(&procs, Some(Path::new(r"D:\Epic Games\Fortnite")), &[]);
        assert_eq!(picked.iter().map(|p| p.name.as_str()).collect::<Vec<_>>(), ["FortniteClient-Win64-Shipping.exe"]);
        let by_name = game_processes(&procs, None, &["fivem_b3095_gtaprocess.exe", "explorer.exe"]);
        assert_eq!(by_name.len(), 1, "named works at any size, Windows parts never");
        procs.clear();
        assert!(game_processes(&procs, Some(Path::new("")), &[]).is_empty());
        assert_eq!(boost_for(4), Boost::AboveNormal);
        assert_eq!(boost_for(8), Boost::High);
    }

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
