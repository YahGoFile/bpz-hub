//! What the setup does, step by step. Windows facts come from the registry
//! (`reg`) and small PowerShell one-liners; the parsing is tested.

use bpz_core::{cmd, process, reg, HubError};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::time::Duration;

pub const APP_NAME: &str = "Wain Hub";
pub const OLD_NAMES: &[&str] = &["BPZ Hub", "Pitwall Hub"];
const UNINSTALL_KEYS: &[&str] = &[
    "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall",
    "HKLM\\Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall",
    "HKLM\\Software\\WOW6432Node\\Microsoft\\Windows\\CurrentVersion\\Uninstall",
];
const RUN_KEY: &str = "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Run";

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Installed {
    pub name: String,
    pub version: Option<String>,
    pub exe: Option<PathBuf>,
    pub uninstall: Option<String>,
}

/// Reads one uninstall entry from `reg query` output.
pub fn parse_entry(name: &str, output: &str) -> Option<Installed> {
    let values = reg::parse_query(output);
    let get = |n: &str| values.iter().find(|v| v.name.eq_ignore_ascii_case(n)).map(|v| v.data.trim().to_string()).filter(|v| !v.is_empty());
    let display = get("DisplayName")?;
    if !display.eq_ignore_ascii_case(name) {
        return None;
    }
    let exe = get("DisplayIcon").map(|d| PathBuf::from(d.trim_matches('"').split(",").next().unwrap_or("").trim_matches('"')));
    Some(Installed { name: display, version: get("DisplayVersion"), exe, uninstall: get("UninstallString") })
}

/// Finds an installed app by its name in Apps & features.
pub fn find(name: &str) -> Option<Installed> {
    UNINSTALL_KEYS.iter().find_map(|base| {
        let out = cmd::run("reg", &["query", &format!("{base}\\{name}")]).ok()?;
        parse_entry(name, &out)
    })
}

/// `"C:\x\uninstall.exe" /arg` -> ("C:\x\uninstall.exe", ["/arg"])
pub fn split_command(command: &str) -> Option<(String, Vec<String>)> {
    let c = command.trim();
    let (exe, rest) = if let Some(stripped) = c.strip_prefix('"') {
        let end = stripped.find('"')?;
        (stripped[..end].to_string(), stripped[end + 1..].trim().to_string())
    } else {
        let lower = c.to_ascii_lowercase();
        let end = lower.find(".exe").map(|i| i + 4)?;
        (c[..end].to_string(), c[end..].trim().to_string())
    };
    Some((exe, rest.split_whitespace().map(String::from).collect()))
}

/// Programs to close before installing (the app itself, old names too).
pub fn app_processes() -> Vec<String> {
    let procs = process::list(&mut sysinfo::System::new());
    let wanted = ["wain hub.exe", "bpz hub.exe", "pitwall hub.exe", "bpz-hub.exe"];
    let mut names: Vec<String> = procs.iter().filter(|p| wanted.contains(&p.name.to_ascii_lowercase().as_str())).map(|p| p.name.clone()).collect();
    names.sort();
    names.dedup();
    names
}

pub fn close_apps() {
    for name in app_processes() {
        let _ = process::close(&name, false);
    }
    std::thread::sleep(Duration::from_secs(2));
    for name in app_processes() {
        let _ = process::close(&name, true);
    }
}

/// Runs an old version's uninstaller quietly. App data stays (same app id).
pub fn uninstall_quietly(entry: &Installed) -> Result<(), HubError> {
    let command = entry.uninstall.as_deref().ok_or_else(|| HubError::msg("No uninstaller found."))?;
    let (exe, mut args) = split_command(command).ok_or_else(|| HubError::msg("Couldn't read the uninstaller."))?;
    if !args.iter().any(|a| a.eq_ignore_ascii_case("/S")) {
        args.push("/S".into());
    }
    let status = cmd::hidden(&exe).args(&args).status().map_err(|e| HubError::msg(format!("Couldn't start the old uninstaller: {e}")))?;
    // NSIS uninstallers copy themselves and return early; give them a moment.
    std::thread::sleep(Duration::from_secs(3));
    if status.success() { Ok(()) } else { Err(HubError::msg("The old version's uninstaller didn't finish.")) }
}

/// Writes the embedded app installer to a temp file and runs it silently.
pub fn run_payload(payload: &[u8], temp: &Path) -> Result<(), HubError> {
    let file = temp.join(format!("wain-hub-app-{}.exe", std::process::id()));
    std::fs::write(&file, payload).map_err(|e| HubError::io("Couldn't unpack the app", e))?;
    let status = cmd::hidden(&file.to_string_lossy()).arg("/S").status();
    let _ = std::fs::remove_file(&file);
    match status {
        Ok(s) if s.success() => Ok(()),
        Ok(s) => Err(HubError::msg(format!("The app installer stopped (code {}).", s.code().unwrap_or(-1)))),
        Err(e) => Err(HubError::msg(format!("Couldn't start the app installer: {e}"))),
    }
}

fn powershell(script: &str) -> Result<String, HubError> {
    cmd::run("powershell", &["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-Command", script])
}

/// PowerShell single-quoted string.
pub fn ps_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "''"))
}

pub fn desktop_dir() -> Option<PathBuf> {
    powershell("[Environment]::GetFolderPath('Desktop')").ok().map(|s| PathBuf::from(s.trim())).filter(|p| p.is_dir())
}

/// Creates or removes the desktop shortcut so it matches the tick box.
pub fn set_desktop_shortcut(exe: &Path, wanted: bool) -> Result<(), HubError> {
    let Some(desktop) = desktop_dir() else { return Ok(()) };
    let link = desktop.join(format!("{APP_NAME}.lnk"));
    if !wanted {
        if link.exists() {
            std::fs::remove_file(&link).map_err(|e| HubError::io("Couldn't remove the desktop shortcut", e))?;
        }
        return Ok(());
    }
    if link.exists() {
        return Ok(());
    }
    let script = format!(
        "$s=(New-Object -ComObject WScript.Shell).CreateShortcut({}); $s.TargetPath={}; $s.WorkingDirectory={}; $s.Save()",
        ps_quote(&link.to_string_lossy()),
        ps_quote(&exe.to_string_lossy()),
        ps_quote(&exe.parent().map(|p| p.to_string_lossy().to_string()).unwrap_or_default())
    );
    powershell(&script).map(|_| ())
}

/// Start with Windows (minimised to the tray).
pub fn set_autostart(exe: &Path, wanted: bool) -> Result<(), HubError> {
    if wanted {
        let value = format!("\"{}\" --minimized", exe.display());
        cmd::run("reg", &["add", RUN_KEY, "/v", APP_NAME, "/t", "REG_SZ", "/d", &value, "/f"]).map(|_| ())
    } else {
        let _ = cmd::run("reg", &["delete", RUN_KEY, "/v", APP_NAME, "/f"]);
        Ok(())
    }
}

/// Where the app ends up when the registry doesn't say (Tauri's per-user default).
pub fn default_exe() -> Option<PathBuf> {
    let dir = PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join(APP_NAME);
    ["Wain Hub.exe", "bpz-hub.exe"].iter().map(|n| dir.join(n)).find(|p| p.is_file())
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Options {
    pub desktop_shortcut: bool,
    pub start_with_windows: bool,
    pub remove_old: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_uninstall_entries() {
        let out = "\nHKEY_CURRENT_USER\\Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\BPZ Hub\n    DisplayName    REG_SZ    BPZ Hub\n    DisplayVersion    REG_SZ    0.1.0\n    DisplayIcon    REG_SZ    C:\\Users\\R\\AppData\\Local\\BPZ Hub\\BPZ Hub.exe\n    UninstallString    REG_SZ    \"C:\\Users\\R\\AppData\\Local\\BPZ Hub\\uninstall.exe\"\n";
        let e = parse_entry("BPZ Hub", out).unwrap();
        assert_eq!(e.version.as_deref(), Some("0.1.0"));
        assert!(e.exe.unwrap().to_string_lossy().ends_with("BPZ Hub.exe"));
        assert!(parse_entry("Wain Hub", out).is_none(), "only the exact app");
        let (exe, args) = split_command(e.uninstall.as_deref().unwrap()).unwrap();
        assert!(exe.ends_with("uninstall.exe"));
        assert!(args.is_empty());
    }

    #[test]
    fn splits_commands_and_quotes_safely() {
        assert_eq!(split_command("C:\\a b\\un.exe /S /x").unwrap(), ("C:\\a b\\un.exe".to_string(), vec!["/S".to_string(), "/x".to_string()]));
        assert_eq!(split_command("\"C:\\x\\u.exe\" /S").unwrap().1, vec!["/S"]);
        assert!(split_command("\"broken").is_none());
        assert_eq!(ps_quote("C:\\Ray's PC\\x"), "'C:\\Ray''s PC\\x'");
    }

    #[test]
    fn display_icon_with_index_is_trimmed() {
        let out = "\nHKEY\\x\n    DisplayName    REG_SZ    Wain Hub\n    DisplayIcon    REG_SZ    \"C:\\A\\Wain Hub.exe\",0\n";
        assert_eq!(parse_entry("Wain Hub", out).unwrap().exe.unwrap(), PathBuf::from("C:\\A\\Wain Hub.exe"));
    }
}
