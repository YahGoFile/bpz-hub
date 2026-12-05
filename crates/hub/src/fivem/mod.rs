//! FiveM: server card, restart watch, crew radar, mod sets, crash doctor,
//! one-click fix and GTA graphics presets.

pub mod crash;
pub mod gta;
pub mod mods;
pub mod server;
pub mod watch;

use std::path::PathBuf;

/// %LOCALAPPDATA%\FiveM (FiveM.exe lives here, the data in FiveM.app).
pub fn install_dir() -> Option<PathBuf> {
    let dir = PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("FiveM");
    dir.join("FiveM.app").is_dir().then_some(dir)
}

pub fn app_dir() -> Option<PathBuf> {
    install_dir().map(|d| d.join("FiveM.app"))
}

/// Everything FiveM and the Rockstar launcher run, for "is FiveM open" and One-click fix.
pub fn is_fivem_process(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    n == "fivem.exe"
        || (n.starts_with("fivem_") && n.ends_with(".exe"))
        || n == "gta5.exe"
        || n == "playgtav.exe"
        || n == "gtavlauncher.exe"
        || n == "rockstarservice.exe"
        || n == "socialclubhelper.exe"
        || n == "rockstarerrorhandler.exe"
}

/// Is the game itself running (not just the launcher)?
pub fn is_game_process(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    n.starts_with("fivem_") && n.contains("gtaprocess") || n == "gta5.exe"
}

#[cfg(test)]
mod tests {
    #[test]
    fn recognises_fivem_processes() {
        assert!(super::is_fivem_process("FiveM_b3095_GTAProcess.exe"));
        assert!(super::is_fivem_process("FiveM.exe"));
        assert!(!super::is_fivem_process("Launcher.exe"), "generic name: never closed by mistake");
        assert!(super::is_game_process("FiveM_b3095_GTAProcess.exe"));
        assert!(!super::is_game_process("FiveM_ChromeBrowser.exe"));
    }
}
