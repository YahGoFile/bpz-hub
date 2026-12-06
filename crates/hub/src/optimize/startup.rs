//! Startup apps, the same list Task Manager shows. Turning one off writes the
//! same "StartupApproved" flag Task Manager uses, so it's undone the same way.

use crate::reg::{self, RegValue};
use crate::error::Result;
use serde::Serialize;
use std::path::{Path, PathBuf};

const RUN: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const RUN32: &str = "Software\\WOW6432Node\\Microsoft\\Windows\\CurrentVersion\\Run";
const APPROVED: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved";

#[derive(Debug, Clone, Copy, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum Impact {
    High,
    Medium,
    Low,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct StartupApp {
    /// Stable id: "<scope>|<kind>|<name>".
    pub id: String,
    pub name: String,
    pub command: String,
    /// "Current user" or "All users" (all users needs admin to change).
    pub scope: String,
    pub enabled: bool,
    pub impact: Impact,
    /// Plain-English advice, e.g. "Keep: audio driver".
    pub advice: String,
    pub needs_admin: bool,
}

/// Heavy at startup (from experience; Task Manager's own rating needs a boot trace).
const HEAVY: &[&str] = &[
    "discord", "steam", "epic", "spotify", "teams", "onedrive", "adobe", "creative cloud", "razer", "synapse", "icue",
    "corsair", "armoury", "nzxt", "cam", "wallpaper", "opera", "chrome", "edge", "skype", "zoom", "dropbox", "logitech g hub",
    "lghub", "msi center", "battle.net", "ea app", "origin", "ubisoft", "rockstar", "overwolf", "medal", "outplayed", "obs",
];
/// Things that should stay on.
const KEEP: &[(&str, &str)] = &[
    ("securityhealth", "Keep: Windows Security"),
    ("rtkaud", "Keep: Realtek audio driver"),
    ("realtek", "Keep: Realtek audio driver"),
    ("nvidia", "Keep: NVIDIA driver helper"),
    ("amd", "Keep: AMD driver helper"),
    ("radeon", "Keep: AMD driver helper"),
    ("igfx", "Keep: Intel graphics helper"),
    ("wain hub", "Keep: Wain Hub"),
    ("bpz", "Keep: Wain Hub"),
    ("vb-audio", "Keep: VB-CABLE (mic setup)"),
];

pub fn rate(name: &str, command: &str) -> (Impact, String) {
    let hay = format!("{} {}", name.to_lowercase(), command.to_lowercase());
    if let Some((_, advice)) = KEEP.iter().find(|(k, _)| hay.contains(k)) {
        return (Impact::Low, advice.to_string());
    }
    if HEAVY.iter().any(|h| hay.contains(h)) {
        return (Impact::High, "Safe to turn off. Opens when you start it yourself.".to_string());
    }
    (Impact::Medium, "Usually safe to turn off if you don't need it straight away.".to_string())
}

/// StartupApproved flag: first byte odd (03, 07) = turned off.
pub fn approved_enabled(data: &str) -> bool {
    u8::from_str_radix(data.get(0..2).unwrap_or("02"), 16).map(|b| b & 1 == 0).unwrap_or(true)
}

/// Builds the list from Run values, startup folder files and approval flags.
pub fn assemble(run: &[(String, RegValue)], folder: &[(String, PathBuf)], approved: &[(String, String, RegValue)]) -> Vec<StartupApp> {
    let mut out = Vec::new();
    let flag = |scope: &str, kind: &str, name: &str| {
        approved
            .iter()
            .find(|(s, k, v)| s == scope && k == kind && v.name.eq_ignore_ascii_case(name))
            .map(|(_, _, v)| approved_enabled(&v.data))
            .unwrap_or(true)
    };
    for (scope, value) in run {
        if value.name.is_empty() {
            continue;
        }
        let kind = if value.key.contains("WOW6432Node") { "Run32" } else { "Run" };
        let (impact, advice) = rate(&value.name, &value.data);
        out.push(StartupApp {
            id: format!("{scope}|{kind}|{}", value.name),
            name: value.name.clone(),
            command: value.data.clone(),
            scope: if scope == "HKCU" { "Current user" } else { "All users" }.into(),
            enabled: flag(scope, kind, &value.name),
            impact,
            advice,
            needs_admin: scope == "HKLM",
        });
    }
    for (scope, file) in folder {
        // Split on both slashes so Windows paths work the same everywhere.
        let full = file.to_string_lossy();
        let file_name = full.rsplit(['\\', '/']).next().unwrap_or_default().to_string();
        if file_name.eq_ignore_ascii_case("desktop.ini") {
            continue;
        }
        let name = Path::new(&file_name).file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or(file_name.clone());
        let (impact, advice) = rate(&name, &file.to_string_lossy());
        out.push(StartupApp {
            id: format!("{scope}|StartupFolder|{file_name}"),
            name,
            command: file.to_string_lossy().to_string(),
            scope: if scope == "HKCU" { "Current user" } else { "All users" }.into(),
            enabled: flag(scope, "StartupFolder", &file_name),
            impact,
            advice,
            needs_admin: scope == "HKLM",
        });
    }
    out.sort_by(|a, b| (a.impact as u8).cmp(&(b.impact as u8)).then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase())));
    out
}

pub fn list() -> Vec<StartupApp> {
    let mut run = Vec::new();
    for (scope, key) in [("HKCU", RUN), ("HKLM", RUN), ("HKLM", RUN32)] {
        run.extend(reg::query(&format!("{scope}\\{key}")).into_iter().map(|v| (scope.to_string(), v)));
    }
    let mut folder = Vec::new();
    let user = std::env::var("APPDATA").map(|a| PathBuf::from(a).join("Microsoft\\Windows\\Start Menu\\Programs\\Startup"));
    let all = std::env::var("ProgramData").map(|a| PathBuf::from(a).join("Microsoft\\Windows\\Start Menu\\Programs\\Startup"));
    for (scope, dir) in [("HKCU", user), ("HKLM", all)] {
        if let Ok(Ok(entries)) = dir.map(std::fs::read_dir) {
            folder.extend(entries.flatten().map(|e| (scope.to_string(), e.path())));
        }
    }
    let mut approved = Vec::new();
    for scope in ["HKCU", "HKLM"] {
        for kind in ["Run", "Run32", "StartupFolder"] {
            approved.extend(reg::query(&format!("{scope}\\{APPROVED}\\{kind}")).into_iter().map(|v| (scope.to_string(), kind.to_string(), v)));
        }
    }
    assemble(&run, &folder, &approved)
}

/// Same bytes Task Manager writes.
pub fn set_enabled(id: &str, enabled: bool) -> Result<()> {
    let mut parts = id.splitn(3, '|');
    let (Some(scope), Some(kind), Some(name)) = (parts.next(), parts.next(), parts.next()) else {
        return Err(crate::HubError::msg("Unknown startup app."));
    };
    let data = if enabled { "020000000000000000000000" } else { "030000000000000000000000" };
    reg::set_binary(&format!("{scope}\\{APPROVED}\\{kind}"), name, data).map_err(|e| {
        if scope == "HKLM" {
            crate::HubError::msg(format!("{name} starts for all users, so Windows needs admin to change it. Run Wain Hub as admin once, or change it in Task Manager. ({e})"))
        } else {
            e
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(key: &str, name: &str, data: &str) -> RegValue {
        RegValue { key: key.into(), name: name.into(), kind: "REG_SZ".into(), data: data.into() }
    }

    #[test]
    fn flags_and_ratings() {
        assert!(approved_enabled("020000000000000000000000"));
        assert!(!approved_enabled("030000000000000000000000"));
        assert!(!approved_enabled("07000000"));
        assert!(approved_enabled("06000000"));
        assert_eq!(rate("Discord", "Update.exe").0, Impact::High);
        assert_eq!(rate("RtkAudUService", "x").0, Impact::Low);
        assert!(rate("SecurityHealth", "x").1.starts_with("Keep"));
    }

    #[test]
    fn assembles_with_approval_flags() {
        let run = vec![
            ("HKCU".to_string(), v("HKEY_CURRENT_USER\\...\\Run", "Discord", "Update.exe")),
            ("HKLM".to_string(), v("HKEY_LOCAL_MACHINE\\...\\Run", "SecurityHealth", "x.exe")),
        ];
        let folder = vec![("HKCU".to_string(), PathBuf::from("C:\\S\\Spotify.lnk")), ("HKCU".to_string(), PathBuf::from("C:\\S\\desktop.ini"))];
        let approved = vec![("HKCU".to_string(), "Run".to_string(), RegValue { key: String::new(), name: "Discord".into(), kind: "REG_BINARY".into(), data: "03000000".into() })];
        let apps = assemble(&run, &folder, &approved);
        assert_eq!(apps.len(), 3);
        let discord = apps.iter().find(|a| a.name == "Discord").unwrap();
        assert!(!discord.enabled);
        assert_eq!(discord.id, "HKCU|Run|Discord");
        let spotify = apps.iter().find(|a| a.name == "Spotify").unwrap();
        assert_eq!(spotify.id, "HKCU|StartupFolder|Spotify.lnk");
        assert!(apps.iter().find(|a| a.name == "SecurityHealth").unwrap().needs_admin);
        assert_eq!(apps[0].impact, Impact::High, "heaviest first");
    }
}
