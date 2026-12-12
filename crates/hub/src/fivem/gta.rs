//! GTA V graphics presets. Changes only settings that already exist in
//! settings.xml, and backs the file up first.

use crate::error::{HubError, Result};
use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Preset {
    pub id: &'static str,
    pub name: &'static str,
    pub blurb: &'static str,
    pub values: &'static [(&'static str, &'static str)],
}

pub const PRESETS: &[Preset] = &[
    Preset {
        id: "all-normal",
        name: "All normal",
        blurb: "Every graphics option on Normal, motion blur off. Clean and steady for RP.",
        values: &[
            // Quality levels: 0 = Normal for these; shadows, SSAO and tessellation use 1 for Normal.
            ("TextureQuality", "0"), ("ShaderQuality", "0"), ("ShadowQuality", "1"), ("ReflectionQuality", "0"), ("ReflectionMSAA", "0"),
            ("SSAO", "1"), ("AnisotropicFiltering", "16"), ("MSAA", "0"), ("FXAA", "1"), ("GrassQuality", "0"), ("ParticleQuality", "0"),
            ("WaterQuality", "0"), ("PostFX", "0"), ("Tessellation", "1"), ("LodScale", "1.000000"), ("PedLodBias", "0.200000"),
            ("VehicleLodBias", "0.200000"), ("CityDensity", "1.000000"), ("PedVarietyMultiplier", "1.000000"),
            ("VehicleVarietyMultiplier", "1.000000"), ("MaxLodScale", "0.000000"), ("MotionBlurStrength", "0.000000"), ("DoF", "false"),
            ("Shadow_SoftShadows", "1"), ("UltraShadows_Enabled", "false"), ("Shadow_ParticleShadows", "true"), ("Shadow_LongShadows", "false"),
            ("Shadow_Distance", "1.000000"), ("SamplingMode", "0"),
        ],
    },
    Preset {
        id: "max-fps",
        name: "Max FPS",
        blurb: "Every setting turned down for the most FPS, except textures: those stay as you set them.",
        values: &[
            // No TextureQuality on purpose: textures cost video memory, not FPS, and low ones look awful.
            ("ShaderQuality", "0"), ("ShadowQuality", "1"), ("ReflectionQuality", "0"), ("ReflectionMSAA", "0"),
            ("SSAO", "0"), ("AnisotropicFiltering", "4"), ("MSAA", "0"), ("FXAA", "1"), ("GrassQuality", "0"), ("ParticleQuality", "0"),
            ("WaterQuality", "0"), ("PostFX", "0"), ("Tessellation", "0"), ("LodScale", "0.700000"), ("PedLodBias", "0.000000"),
            ("VehicleLodBias", "0.000000"), ("CityDensity", "0.600000"), ("PedVarietyMultiplier", "0.600000"),
            ("VehicleVarietyMultiplier", "0.600000"), ("MaxLodScale", "0.000000"), ("MotionBlurStrength", "0.000000"), ("DoF", "false"),
            ("Shadow_SoftShadows", "0"), ("UltraShadows_Enabled", "false"), ("Shadow_ParticleShadows", "false"), ("Shadow_LongShadows", "false"),
            ("Shadow_Distance", "1.000000"), ("SamplingMode", "0"),
        ],
    },
    Preset {
        id: "balanced",
        name: "Balanced",
        blurb: "Looks good, stays smooth. The safe default.",
        values: &[
            ("TextureQuality", "2"), ("ShaderQuality", "1"), ("ShadowQuality", "2"), ("ReflectionQuality", "1"), ("ReflectionMSAA", "0"),
            ("SSAO", "1"), ("AnisotropicFiltering", "16"), ("MSAA", "0"), ("FXAA", "1"), ("GrassQuality", "1"), ("ParticleQuality", "1"),
            ("WaterQuality", "1"), ("PostFX", "1"), ("Tessellation", "1"), ("LodScale", "0.850000"), ("PedLodBias", "0.200000"),
            ("VehicleLodBias", "0.200000"), ("CityDensity", "0.800000"), ("PedVarietyMultiplier", "0.800000"),
            ("VehicleVarietyMultiplier", "0.800000"), ("MaxLodScale", "0.000000"), ("MotionBlurStrength", "0.000000"), ("DoF", "false"),
            ("Shadow_SoftShadows", "1"), ("UltraShadows_Enabled", "false"), ("Shadow_ParticleShadows", "true"), ("Shadow_LongShadows", "false"),
            ("Shadow_Distance", "1.000000"), ("SamplingMode", "0"),
        ],
    },
    Preset {
        id: "pretty",
        name: "Pretty",
        blurb: "High everything for screenshots and strong PCs.",
        values: &[
            ("TextureQuality", "2"), ("ShaderQuality", "2"), ("ShadowQuality", "3"), ("ReflectionQuality", "3"), ("ReflectionMSAA", "0"),
            ("SSAO", "2"), ("AnisotropicFiltering", "16"), ("MSAA", "2"), ("FXAA", "1"), ("GrassQuality", "3"), ("ParticleQuality", "2"),
            ("WaterQuality", "2"), ("PostFX", "3"), ("Tessellation", "3"), ("LodScale", "1.000000"), ("PedLodBias", "0.200000"),
            ("VehicleLodBias", "0.200000"), ("CityDensity", "1.000000"), ("PedVarietyMultiplier", "1.000000"),
            ("VehicleVarietyMultiplier", "1.000000"), ("MaxLodScale", "0.400000"), ("MotionBlurStrength", "0.000000"), ("DoF", "true"),
            ("Shadow_SoftShadows", "3"), ("UltraShadows_Enabled", "false"), ("Shadow_ParticleShadows", "true"), ("Shadow_LongShadows", "true"),
            ("Shadow_Distance", "1.000000"), ("SamplingMode", "0"),
        ],
    },
];

/// Documents\Rockstar Games\GTA V\settings.xml (also under OneDrive).
pub fn settings_path() -> Option<PathBuf> {
    documents_dirs().into_iter().map(|d| d.join("Rockstar Games\\GTA V\\settings.xml")).find(|p| p.is_file())
}

/// Every place Documents might be: where Windows says, then the usual spots.
pub fn documents_dirs() -> Vec<PathBuf> {
    let home = std::env::var_os("USERPROFILE").map(PathBuf::from);
    // Where Windows really keeps Documents (moved drives, OneDrive backup).
    let shell = crate::reg::value(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\User Shell Folders", "Personal").map(|p| PathBuf::from(expand_env(&p)));
    let mut docs: Vec<PathBuf> = shell.into_iter().collect();
    if let Some(home) = &home {
        docs.extend(["Documents", "OneDrive\\Documents", "OneDrive\\Dokumente"].iter().map(|d| home.join(d)));
    }
    docs
}

/// FiveM's own copy of the GTA graphics settings. FiveM ignores the one in
/// Documents, so presets must be written here too.
pub fn fivem_settings_path() -> Option<PathBuf> {
    let p = PathBuf::from(std::env::var_os("APPDATA")?).join("CitizenFX").join("gta5_settings.xml");
    p.is_file().then_some(p)
}

/// `%USERPROFILE%\Documents` → real path (only the env vars it uses).
fn expand_env(path: &str) -> String {
    let mut out = path.to_string();
    for var in ["USERPROFILE", "OneDrive", "HOMEDRIVE", "HOMEPATH", "SystemDrive"] {
        if let Some(v) = std::env::var_os(var) {
            out = out.replace(&format!("%{var}%"), &v.to_string_lossy());
        }
    }
    out
}

/// One GTA settings file: "gta" (story mode / Online) or "fivem".
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsFile {
    pub which: &'static str,
    pub label: &'static str,
    pub path: PathBuf,
}

/// Every settings file found: FiveM's first (that's what Ray plays).
pub fn settings_files() -> Vec<SettingsFile> {
    let mut out = Vec::new();
    if let Some(path) = fivem_settings_path() {
        out.push(SettingsFile { which: "fivem", label: "FiveM", path });
    }
    if let Some(path) = settings_path() {
        out.push(SettingsFile { which: "gta", label: "GTA V", path });
    }
    out
}

/// Applies a preset to every file (each backed up in `backups/<which>`).
/// Returns how many settings changed in total.
pub fn apply_all(files: &[SettingsFile], backups: &Path, preset_id: &str) -> Result<usize> {
    if files.is_empty() {
        return Err(HubError::msg("Couldn't find GTA's or FiveM's graphics settings. Start FiveM once so it creates them."));
    }
    let mut total = 0;
    for f in files {
        let (_, changed) = apply(&f.path, &backups.join(f.which), preset_id)?;
        total += changed;
    }
    Ok(total)
}

/// "Keep this preset" for every file. Returns settings fixed (0 = all fine).
pub fn keep_all(files: &[SettingsFile], backups: &Path, preset_id: &str) -> Result<usize> {
    let mut total = 0;
    for f in files {
        total += keep(&f.path, &backups.join(f.which), preset_id)?.unwrap_or(0);
    }
    Ok(total)
}

/// Puts each file's newest backup back. Errors only if none had a backup.
pub fn restore_all(files: &[SettingsFile], backups: &Path) -> Result<usize> {
    let restored = files.iter().filter(|f| restore_latest(&f.path, &backups.join(f.which)).is_ok()).count();
    if restored == 0 {
        return Err(HubError::msg("No backup yet."));
    }
    Ok(restored)
}

pub fn has_backup(files: &[SettingsFile], backups: &Path) -> bool {
    files.iter().any(|f| fs::read_dir(backups.join(f.which)).map(|mut d| d.next().is_some()).unwrap_or(false))
}

/// Which preset the files match: only if they all match the same one.
pub fn detect_all(files: &[SettingsFile]) -> Option<&'static str> {
    let found: Vec<Option<&str>> = files.iter().map(|f| fs::read_to_string(&f.path).ok().and_then(|x| detect(&x))).collect();
    let first = (*found.first()?)?;
    found.iter().all(|f| *f == Some(first)).then_some(first)
}

/// Value of `<Name value="x" />`.
pub fn get(xml: &str, name: &str) -> Option<String> {
    let start = xml.find(&format!("<{name} value=\""))? + name.len() + 9;
    let end = xml[start..].find('"')? + start;
    Some(xml[start..end].to_string())
}

/// Replaces values of settings that exist; returns the new text and how many changed.
pub fn apply_to(xml: &str, values: &[(&str, &str)]) -> (String, usize) {
    let mut out = xml.to_string();
    let mut changed = 0;
    for (name, value) in values {
        let tag = format!("<{name} value=\"");
        if let Some(i) = out.find(&tag) {
            let start = i + tag.len();
            if let Some(len) = out[start..].find('"') {
                if &out[start..start + len] != *value {
                    out.replace_range(start..start + len, value);
                    changed += 1;
                }
            }
        }
    }
    (out, changed)
}

/// Which preset the file matches (all its settings equal), if any.
pub fn detect(xml: &str) -> Option<&'static str> {
    PRESETS.iter().find(|p| p.values.iter().all(|(n, v)| get(xml, n).is_none_or(|x| x == *v))).map(|p| p.id)
}

/// Backs up, then applies. Returns the backup path.
pub fn apply(settings: &Path, backups: &Path, preset_id: &str) -> Result<(PathBuf, usize)> {
    let preset = PRESETS.iter().find(|p| p.id == preset_id).ok_or_else(|| HubError::msg("Unknown preset."))?;
    let xml = fs::read_to_string(settings).map_err(|e| HubError::io("Couldn't read GTA's settings.xml", e))?;
    if !xml.contains("<Settings") {
        return Err(HubError::msg("GTA's settings.xml doesn't look right, so it was left alone."));
    }
    fs::create_dir_all(backups).map_err(|e| HubError::io("Couldn't create the backup folder", e))?;
    let backup = backups.join(format!("settings-{}.xml", crate::now_secs()));
    fs::copy(settings, &backup).map_err(|e| HubError::io("Couldn't back up settings.xml", e))?;
    let (new_xml, changed) = apply_to(&xml, preset.values);
    fs::write(settings, new_xml).map_err(|e| HubError::io("Couldn't save settings.xml (is GTA open?)", e))?;
    Ok((backup, changed))
}

/// "Keep this preset": if the file has drifted (GTA's menu, a server, an
/// update), puts the preset back. Returns how many settings were fixed, or
/// None when it already matched. Keeps the last 20 backups.
pub fn keep(settings: &Path, backups: &Path, preset_id: &str) -> Result<Option<usize>> {
    let preset = PRESETS.iter().find(|p| p.id == preset_id).ok_or_else(|| HubError::msg("Unknown preset."))?;
    let xml = fs::read_to_string(settings).map_err(|e| HubError::io("Couldn't read GTA's settings.xml", e))?;
    if apply_to(&xml, preset.values).1 == 0 {
        return Ok(None);
    }
    let (_, changed) = apply(settings, backups, preset_id)?;
    prune(backups, 20);
    Ok(Some(changed))
}

fn prune(backups: &Path, keep: usize) {
    let Ok(dir) = fs::read_dir(backups) else { return };
    let mut files: Vec<PathBuf> = dir.flatten().map(|e| e.path()).filter(|p| p.file_name().is_some_and(|n| n.to_string_lossy().starts_with("settings-"))).collect();
    files.sort();
    let extra = files.len().saturating_sub(keep);
    for old in &files[..extra] {
        let _ = fs::remove_file(old);
    }
}

/// Puts the newest backup back.
pub fn restore_latest(settings: &Path, backups: &Path) -> Result<PathBuf> {
    let newest = fs::read_dir(backups)
        .map_err(|_| HubError::msg("No backup yet."))?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.file_name().is_some_and(|n| n.to_string_lossy().starts_with("settings-")))
        .max()
        .ok_or_else(|| HubError::msg("No backup yet."))?;
    fs::copy(&newest, settings).map_err(|e| HubError::io("Couldn't restore settings.xml", e))?;
    Ok(newest)
}

#[cfg(test)]
mod tests {
    use super::*;

    const XML: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<Settings>\n  <graphics>\n    <TextureQuality value=\"2\" />\n    <MSAA value=\"4\" />\n    <LodScale value=\"1.000000\" />\n    <DoF value=\"true\" />\n  </graphics>\n</Settings>\n";

    #[test]
    fn max_fps_never_touches_textures() {
        let (out, _) = apply_to(XML, preset("max-fps").values);
        assert_eq!(get(&out, "TextureQuality").as_deref(), Some("2"));
        assert_eq!(get(&out, "MSAA").as_deref(), Some("0"));
        assert!(preset("max-fps").values.iter().all(|(n, _)| *n != "TextureQuality"));
    }

    fn preset(id: &str) -> &'static Preset {
        PRESETS.iter().find(|p| p.id == id).unwrap()
    }

    #[test]
    fn all_normal_turns_motion_blur_off() {
        let xml = XML.replace("<DoF value=\"true\" />", "<DoF value=\"true\" />\n    <MotionBlurStrength value=\"0.500000\" />\n    <ShadowQuality value=\"3\" />");
        let (out, _) = apply_to(&xml, preset("all-normal").values);
        assert_eq!(get(&out, "MotionBlurStrength").as_deref(), Some("0.000000"));
        assert_eq!(get(&out, "TextureQuality").as_deref(), Some("0"));
        assert_eq!(get(&out, "ShadowQuality").as_deref(), Some("1"));
        assert_eq!(get(&out, "DoF").as_deref(), Some("false"));
        assert_eq!(detect(&out), Some("all-normal"));
        // Every preset turns motion blur off, and ids are unique.
        assert!(PRESETS.iter().all(|p| p.values.contains(&("MotionBlurStrength", "0.000000"))));
        let mut ids: Vec<_> = PRESETS.iter().map(|p| p.id).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), PRESETS.len());
    }

    #[test]
    fn writes_both_fivem_and_gta_files() {
        let dir = tempfile::tempdir().unwrap();
        let backups = dir.path().join("b");
        let files: Vec<SettingsFile> = [("fivem", "FiveM"), ("gta", "GTA V")]
            .iter()
            .map(|(which, label)| {
                let path = dir.path().join(format!("{which}.xml"));
                fs::write(&path, XML).unwrap();
                SettingsFile { which, label, path }
            })
            .collect();
        assert!(apply_all(&[], &backups, "all-normal").is_err());
        assert_eq!(detect_all(&files), None);
        let changed = apply_all(&files, &backups, "all-normal").unwrap();
        assert!(changed > 0);
        for f in &files {
            let xml = fs::read_to_string(&f.path).unwrap();
            assert_eq!(get(&xml, "TextureQuality").as_deref(), Some("0"), "{} not written", f.label);
        }
        assert_eq!(detect_all(&files), Some("all-normal"));
        assert!(has_backup(&files, &backups));

        // GTA's own menu changes only the GTA file: keep fixes just that one.
        fs::write(&files[1].path, XML).unwrap();
        assert_eq!(detect_all(&files), None, "files disagree");
        assert!(keep_all(&files, &backups, "all-normal").unwrap() > 0);
        assert_eq!(keep_all(&files, &backups, "all-normal").unwrap(), 0);
        assert_eq!(detect_all(&files), Some("all-normal"));

        assert_eq!(restore_all(&files, &backups).unwrap(), 2);
        assert!(restore_all(&files, &dir.path().join("none")).is_err());
    }

    #[test]
    fn keep_only_writes_when_something_drifted() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("settings.xml");
        let backups = dir.path().join("b");
        fs::write(&file, XML).unwrap();
        assert!(keep(&file, &backups, "all-normal").unwrap().is_some());
        assert_eq!(keep(&file, &backups, "all-normal").unwrap(), None, "already matching: no write, no backup");
        assert_eq!(fs::read_dir(&backups).unwrap().count(), 1);
        for i in 0..25 {
            fs::write(backups.join(format!("settings-{}.xml", 1000 + i)), "x").unwrap();
        }
        fs::write(&file, XML).unwrap();
        keep(&file, &backups, "all-normal").unwrap();
        assert_eq!(fs::read_dir(&backups).unwrap().count(), 20);
    }

    #[test]
    fn applies_only_existing_settings() {
        let (out, changed) = apply_to(XML, preset("max-fps").values);
        assert_eq!(changed, 3);
        assert_eq!(get(&out, "TextureQuality").as_deref(), Some("2"), "textures are left as they were");
        assert_eq!(get(&out, "LodScale").as_deref(), Some("0.700000"));
        assert!(!out.contains("ShaderQuality"), "never adds new settings");
        assert_eq!(detect(&out), Some("max-fps"));
        assert_eq!(detect(XML), None);
    }

    #[test]
    fn backs_up_and_restores() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("settings.xml");
        fs::write(&file, XML).unwrap();
        let (backup, _) = apply(&file, &dir.path().join("b"), "balanced").unwrap();
        assert_eq!(fs::read_to_string(&backup).unwrap(), XML);
        assert_ne!(fs::read_to_string(&file).unwrap(), XML);
        restore_latest(&file, &dir.path().join("b")).unwrap();
        assert_eq!(fs::read_to_string(&file).unwrap(), XML);
        fs::write(&file, "not xml").unwrap();
        assert!(apply(&file, &dir.path().join("b"), "pretty").is_err());
    }
}
