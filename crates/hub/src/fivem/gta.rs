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
        id: "max-fps",
        name: "Max FPS",
        blurb: "Lowest load. For busy RP scenes and older PCs.",
        values: &[
            ("TextureQuality", "1"), ("ShaderQuality", "0"), ("ShadowQuality", "1"), ("ReflectionQuality", "0"), ("ReflectionMSAA", "0"),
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
    let home = PathBuf::from(std::env::var_os("USERPROFILE")?);
    ["Documents", "OneDrive\\Documents", "OneDrive\\Dokumente"]
        .iter()
        .map(|d| home.join(d).join("Rockstar Games\\GTA V\\settings.xml"))
        .find(|p| p.is_file())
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
    fn applies_only_existing_settings() {
        let (out, changed) = apply_to(XML, PRESETS[0].values);
        assert_eq!(changed, 4);
        assert_eq!(get(&out, "TextureQuality").as_deref(), Some("1"));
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
