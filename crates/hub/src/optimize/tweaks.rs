//! Windows tweaks for gaming. Each is a few registry values; turning one on
//! records the old values first so Undo puts back exactly what was there.

use crate::error::{HubError, Result};
use crate::reg;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy)]
pub struct Value {
    pub key: &'static str,
    pub name: &'static str,
    /// "REG_DWORD" or "REG_SZ"
    pub kind: &'static str,
    pub on: &'static str,
}

#[derive(Debug, Clone, Copy)]
pub struct Tweak {
    pub id: &'static str,
    pub name: &'static str,
    pub blurb: &'static str,
    pub category: &'static str,
    /// HKLM keys: Windows asks for admin once.
    pub admin: bool,
    pub restart: bool,
    /// Honest rating of how much it does.
    pub impact: &'static str,
    pub values: &'static [Value],
}

const fn v(key: &'static str, name: &'static str, kind: &'static str, on: &'static str) -> Value {
    Value { key, name, kind, on }
}

pub const TWEAKS: &[Tweak] = &[
    Tweak { id: "game-mode", name: "Game Mode on", blurb: "Windows gives the game priority and holds back updates while you play.", category: "Gaming", admin: false, restart: false, impact: "Small but free", values: &[v("HKCU\\Software\\Microsoft\\GameBar", "AutoGameModeEnabled", "REG_DWORD", "1"), v("HKCU\\Software\\Microsoft\\GameBar", "AllowAutoGameMode", "REG_DWORD", "1")] },
    Tweak { id: "game-dvr-off", name: "Background recording off", blurb: "Stops Xbox Game Bar quietly recording gameplay in the background. Use Medal or NVIDIA for clips instead.", category: "Gaming", admin: false, restart: false, impact: "Can add FPS", values: &[v("HKCU\\System\\GameConfigStore", "GameDVR_Enabled", "REG_DWORD", "0"), v("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\GameDVR", "AppCaptureEnabled", "REG_DWORD", "0")] },
    Tweak { id: "mouse-accel-off", name: "Mouse acceleration off", blurb: "Turns off \"Enhance pointer precision\" so the same hand movement always turns the same amount. Better aim.", category: "Gaming", admin: false, restart: false, impact: "Big for aim", values: &[v("HKCU\\Control Panel\\Mouse", "MouseSpeed", "REG_SZ", "0"), v("HKCU\\Control Panel\\Mouse", "MouseThreshold1", "REG_SZ", "0"), v("HKCU\\Control Panel\\Mouse", "MouseThreshold2", "REG_SZ", "0")] },
    Tweak { id: "gpu-scheduling", name: "Hardware GPU scheduling", blurb: "Lets the graphics card manage its own memory. Needed for DLSS Frame Generation.", category: "Gaming", admin: true, restart: true, impact: "Needed for Frame Gen", values: &[v("HKLM\\SYSTEM\\CurrentControlSet\\Control\\GraphicsDrivers", "HwSchMode", "REG_DWORD", "2")] },
    Tweak { id: "network-throttling-off", name: "Network throttling off", blurb: "Stops Windows limiting network traffic while media plays. May help ping stability.", category: "Network", admin: true, restart: true, impact: "May help", values: &[v("HKLM\\SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\\Multimedia\\SystemProfile", "NetworkThrottlingIndex", "REG_DWORD", "0xffffffff"), v("HKLM\\SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\\Multimedia\\SystemProfile", "SystemResponsiveness", "REG_DWORD", "10")] },
    Tweak { id: "transparency-off", name: "Transparency effects off", blurb: "Plain taskbar and menus. A little less GPU work on older cards.", category: "Windows", admin: false, restart: false, impact: "Small", values: &[v("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize", "EnableTransparency", "REG_DWORD", "0")] },
    Tweak { id: "startup-delay-off", name: "Faster startup apps", blurb: "Removes Windows' 10 second delay before startup apps open.", category: "Windows", admin: false, restart: false, impact: "Quicker boot", values: &[v("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Serialize", "StartupDelayInMSec", "REG_DWORD", "0")] },
    Tweak { id: "web-search-off", name: "No web results in Start", blurb: "Start menu search only shows your apps and files, not Bing.", category: "Windows", admin: false, restart: true, impact: "Faster search", values: &[v("HKCU\\Software\\Policies\\Microsoft\\Windows\\Explorer", "DisableSearchBoxSuggestions", "REG_DWORD", "1")] },
    Tweak { id: "file-extensions", name: "Show file extensions", blurb: "Shows .exe, .zip and so on, so a fake \"photo.jpg.exe\" is easy to spot.", category: "Windows", admin: false, restart: false, impact: "Safer", values: &[v("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced", "HideFileExt", "REG_DWORD", "0")] },
];

pub fn find(id: &str) -> Option<&'static Tweak> {
    TWEAKS.iter().find(|t| t.id == id)
}

/// `reg query` shows DWORDs as hex ("0x1"); compare as numbers.
pub fn same(kind: &str, current: &str, wanted: &str) -> bool {
    if kind == "REG_DWORD" {
        let num = |s: &str| {
            let s = s.trim();
            s.strip_prefix("0x").map(|h| u64::from_str_radix(h, 16).ok()).unwrap_or_else(|| s.parse().ok())
        };
        num(current).is_some() && num(current) == num(wanted)
    } else {
        current.trim() == wanted.trim()
    }
}

/// (key, value name, type, data or None = not set).
pub type RegValues = Vec<(String, String, String, Option<String>)>;

/// Before-values for Undo: (key, name) -> Some(data) or None if it wasn't there.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct UndoStore {
    pub tweaks: BTreeMap<String, RegValues>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TweakState {
    pub id: String,
    pub name: String,
    pub blurb: String,
    pub category: String,
    pub admin: bool,
    pub restart: bool,
    pub impact: String,
    pub on: bool,
    /// Wain Hub changed it and can put the old values back.
    pub can_undo: bool,
}

pub fn read(tweak: &Tweak) -> Vec<Option<String>> {
    tweak.values.iter().map(|v| reg::value(v.key, v.name)).collect()
}

pub fn is_on(tweak: &Tweak, current: &[Option<String>]) -> bool {
    tweak.values.iter().zip(current).all(|(v, c)| c.as_deref().is_some_and(|c| same(v.kind, c, v.on)))
}

pub fn states(undo: &UndoStore) -> Vec<TweakState> {
    TWEAKS
        .iter()
        .map(|t| TweakState {
            id: t.id.into(),
            name: t.name.into(),
            blurb: t.blurb.into(),
            category: t.category.into(),
            admin: t.admin,
            restart: t.restart,
            impact: t.impact.into(),
            on: is_on(t, &read(t)),
            can_undo: undo.tweaks.contains_key(t.id),
        })
        .collect()
}

/// Writes values (`None` deletes the value). Used directly for HKCU and by the
/// admin helper for HKLM. Only keys that belong to a built-in tweak are allowed.
pub fn write(tweak: &Tweak, values: &[(String, String, String, Option<String>)]) -> Result<()> {
    for (key, name, kind, data) in values {
        if !tweak.values.iter().any(|v| v.key == key && v.name == name && v.kind == kind) {
            return Err(HubError::msg("That setting isn't part of this tweak."));
        }
        match data {
            Some(d) => crate::cmd::run("reg", &["add", key, "/v", name, "/t", kind, "/d", d, "/f"])?,
            None => crate::cmd::run("reg", &["delete", key, "/v", name, "/f"]).unwrap_or_default(),
        };
    }
    Ok(())
}

/// Mouse settings only take effect at sign-in unless Windows is told now.
pub fn apply_mouse_now() {
    #[cfg(any(windows, feature = "win-typecheck"))]
    {
        use windows_sys::Win32::UI::WindowsAndMessaging::{SystemParametersInfoW, SPIF_SENDCHANGE, SPIF_UPDATEINIFILE, SPI_SETMOUSE};
        let num = |name: &str, default: i32| reg::value("HKCU\\Control Panel\\Mouse", name).and_then(|v| v.trim().parse().ok()).unwrap_or(default);
        let mut values: [i32; 3] = [num("MouseThreshold1", 6), num("MouseThreshold2", 10), num("MouseSpeed", 1)];
        // SAFETY: SPI_SETMOUSE reads three ints from the pointer, which lives for the call.
        unsafe {
            SystemParametersInfoW(SPI_SETMOUSE, 0, values.as_mut_ptr().cast(), SPIF_UPDATEINIFILE | SPIF_SENDCHANGE);
        }
    }
}

/// What to write to turn a tweak on, and what Undo needs (current values).
pub fn plan_on(tweak: &Tweak) -> (RegValues, RegValues) {
    let before = read(tweak);
    let on = tweak.values.iter().map(|v| (v.key.to_string(), v.name.to_string(), v.kind.to_string(), Some(v.on.to_string()))).collect();
    let undo = tweak.values.iter().zip(before).map(|(v, b)| (v.key.to_string(), v.name.to_string(), v.kind.to_string(), b.map(|d| dword_for_reg_add(v.kind, &d)))).collect();
    (on, undo)
}

/// `reg add` wants DWORDs as decimal or 0x-hex; `reg query` gives 0x-hex, which works as is.
fn dword_for_reg_add(_kind: &str, data: &str) -> String {
    data.trim().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_dwords_as_numbers() {
        assert!(same("REG_DWORD", "0x1", "1"));
        assert!(same("REG_DWORD", "0xffffffff", "0xffffffff"));
        assert!(!same("REG_DWORD", "0x2", "1"));
        assert!(!same("REG_DWORD", "", "0"));
        assert!(same("REG_SZ", "0", "0"));
    }

    #[test]
    fn tweaks_are_well_formed() {
        for t in TWEAKS {
            assert!(!t.values.is_empty());
            for v in t.values {
                assert_eq!(v.key.starts_with("HKLM"), t.admin, "{}: admin flag must match its keys", t.id);
                assert!(v.kind == "REG_DWORD" || v.kind == "REG_SZ");
            }
        }
        let t = find("mouse-accel-off").unwrap();
        assert!(is_on(t, &[Some("0".into()), Some("0".into()), Some("0".into())]));
        assert!(!is_on(t, &[Some("1".into()), Some("6".into()), Some("10".into())]));
        assert!(!is_on(t, &[None, None, None]));
        let wrong = vec![("HKCU\\Evil".to_string(), "x".to_string(), "REG_SZ".to_string(), Some("1".to_string()))];
        assert!(write(t, &wrong).is_err(), "only the tweak's own values can be written");
    }
}
