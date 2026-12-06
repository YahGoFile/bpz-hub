//! Mic cleanup setup with Equalizer APO (free). Wain Hub writes one small
//! include file and adds one line to APO's config, both easy to remove.

use serde::Serialize;
use std::path::{Path, PathBuf};

pub const APO_DIR: &str = "C:\\Program Files\\EqualizerAPO";
pub const INCLUDE: &str = "wain-mic.txt";
pub const INCLUDE_LINE: &str = "Include: wain-mic.txt";

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MicSetup {
    pub apo_installed: bool,
    pub preset_applied: bool,
    pub vb_cable: bool,
    pub mic_name: Option<String>,
    pub configurator: Option<PathBuf>,
    /// Plain next step.
    pub next_step: String,
}

/// Filters: cut rumble, reduce boxiness, add clarity, soften hiss.
pub fn preset(mic_name: &str) -> String {
    let safe: String = mic_name.chars().filter(|c| !matches!(c, '\n' | '\r' | ';' | ':')).collect();
    format!(
        "# Wain Hub mic cleanup. Delete this file or the Include line in config.txt to turn it off.\nDevice: {safe}\nPreamp: -2 dB\nFilter: ON HP Fc 90 Hz\nFilter: ON PK Fc 250 Hz Gain -3 dB Q 1.0\nFilter: ON PK Fc 3500 Hz Gain 3 dB Q 1.2\nFilter: ON HS Fc 9000 Hz Gain -2 dB\nDevice: all\n"
    )
}

/// Adds the include line once; returns None if it's already there.
pub fn with_include(config: &str) -> Option<String> {
    if config.lines().any(|l| l.trim().eq_ignore_ascii_case(INCLUDE_LINE)) {
        return None;
    }
    let mut out = config.trim_end().to_string();
    out.push('\n');
    out.push_str(INCLUDE_LINE);
    out.push('\n');
    Some(out)
}

pub fn without_include(config: &str) -> String {
    config.lines().filter(|l| !l.trim().eq_ignore_ascii_case(INCLUDE_LINE)).collect::<Vec<_>>().join("\n") + "\n"
}

pub fn status(apo_dir: &Path, device_names: &[String], default_mic: Option<&str>) -> MicSetup {
    let config = apo_dir.join("config").join("config.txt");
    let apo_installed = config.is_file();
    let preset_applied = std::fs::read_to_string(&config).ok().is_some_and(|c| with_include(&c).is_none()) && apo_dir.join("config").join(INCLUDE).is_file();
    let vb_cable = device_names.iter().any(|n| n.contains("CABLE") || n.contains("VB-Audio"));
    let configurator = Some(apo_dir.join("Configurator.exe")).filter(|p| p.is_file());
    let next_step = if !apo_installed {
        "Install Equalizer APO (free), and tick your microphone in its Configurator when it asks.".to_string()
    } else if !preset_applied {
        "Apply the Wain mic preset. Windows will ask for permission once.".to_string()
    } else {
        "Done. Test it in Discord's voice settings. If it sounds off, make sure your mic is ticked in the APO Configurator.".to_string()
    };
    MicSetup { apo_installed, preset_applied, vb_cable, mic_name: default_mic.map(String::from), configurator, next_step }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn include_is_added_once_and_removable() {
        let c = "Preamp: 0 dB\n";
        let with = with_include(c).unwrap();
        assert!(with.ends_with("Include: wain-mic.txt\n"));
        assert!(with_include(&with).is_none());
        assert_eq!(without_include(&with).trim(), "Preamp: 0 dB");
    }

    #[test]
    fn preset_is_safe_and_scoped_to_the_mic() {
        let p = preset("Microphone (Yeti)\nEvil: x");
        assert!(p.contains("Device: Microphone (Yeti)Evil x"));
        assert!(p.trim_end().ends_with("Device: all"));
    }

    #[test]
    fn status_steps() {
        let dir = tempfile::tempdir().unwrap();
        assert!(status(dir.path(), &[], None).next_step.starts_with("Install"));
        std::fs::create_dir_all(dir.path().join("config")).unwrap();
        std::fs::write(dir.path().join("config/config.txt"), "Preamp: 0 dB\n").unwrap();
        assert!(status(dir.path(), &[], None).next_step.starts_with("Apply"));
        std::fs::write(dir.path().join("config/config.txt"), "Include: wain-mic.txt\n").unwrap();
        std::fs::write(dir.path().join("config/wain-mic.txt"), "x").unwrap();
        let s = status(dir.path(), &["CABLE Output (VB-Audio Virtual Cable)".into()], Some("Yeti"));
        assert!(s.preset_applied && s.vb_cable);
    }
}
