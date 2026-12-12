//! Max FPS presets for other games. Same rules as the GTA presets: only
//! settings that already exist in the game's own file are changed, the file
//! is backed up first, and textures are never touched (they cost video
//! memory, not FPS, and low ones look awful).

use crate::error::{HubError, Result};
use std::fs;
use std::path::{Path, PathBuf};

/// How the game writes its settings.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Format {
    /// `Key=Value` lines (Unreal ini files).
    Ini,
    /// `key:value` lines (Minecraft options.txt).
    Colon,
    /// `"key"  "value"` lines (Source engine, Apex videoconfig.txt).
    Quoted,
}

/// Where the settings file lives, under a Windows folder.
#[derive(Debug, Clone, Copy)]
pub enum Base {
    LocalAppData,
    AppData,
    UserProfile,
    Documents,
}

#[derive(Debug, Clone)]
pub struct Profile {
    pub id: &'static str,
    pub name: &'static str,
    /// Words that appear in the game's name in Steam/Epic, lowercase.
    pub matches: &'static [&'static str],
    /// The game's own processes: it saves settings when it quits, so it must be closed.
    pub procs: &'static [&'static str],
    pub base: Base,
    pub file: &'static str,
    pub format: Format,
    pub values: &'static [(&'static str, &'static str)],
    pub blurb: &'static str,
}

pub const PROFILES: &[Profile] = &[
    Profile {
        id: "fortnite",
        name: "Fortnite",
        matches: &["fortnite"],
        procs: &["fortniteclient-win64-shipping.exe", "fortnitelauncher.exe"],
        base: Base::LocalAppData,
        file: r"FortniteGame\Saved\Config\WindowsClient\GameUserSettings.ini",
        format: Format::Ini,
        values: &[
            // View distance stays Medium so players far away still show up.
            ("sg.ViewDistanceQuality", "1"), ("sg.AntiAliasingQuality", "0"), ("sg.ShadowQuality", "0"),
            ("sg.GlobalIlluminationQuality", "0"), ("sg.ReflectionQuality", "0"), ("sg.PostProcessQuality", "0"),
            ("sg.EffectsQuality", "0"), ("sg.FoliageQuality", "0"), ("sg.ShadingQuality", "0"),
            ("bUseVSync", "False"), ("bMotionBlur", "False"), ("bShowGrass", "False"), ("FrameRateLimit", "0.000000"),
        ],
        blurb: "Shadows, effects, post processing and grass off, view distance Medium, no frame cap. Textures untouched.",
    },
    Profile {
        id: "apex",
        name: "Apex Legends",
        matches: &["apex legends"],
        procs: &["r5apex.exe", "r5apex_dx12.exe"],
        base: Base::UserProfile,
        file: r"Saved Games\Respawn\Apex\local\videoconfig.txt",
        format: Format::Quoted,
        values: &[
            ("setting.mat_vsync_mode", "0"), ("setting.mat_antialias_mode", "0"), ("setting.csm_enabled", "0"),
            ("setting.csm_coverage", "0"), ("setting.ssao_enabled", "0"), ("setting.volumetric_lighting", "0"),
            ("setting.r_createmodeldecals", "0"), ("setting.r_decals", "0"), ("setting.particle_cpu_level", "0"),
            ("setting.cl_ragdoll_maxcount", "0"), ("setting.mat_depthfeather_enable", "0"), ("setting.r_lod_switch_scale", "0.6"),
            ("setting.dvs_enable", "0"),
        ],
        blurb: "Sun shadows, ambient occlusion, volumetric light, decals and V-Sync off. Texture budget untouched.",
    },
    Profile {
        id: "rocket-league",
        name: "Rocket League",
        matches: &["rocket league"],
        procs: &["rocketleague.exe"],
        base: Base::Documents,
        file: r"My Games\Rocket League\TAGame\Config\TASystemSettings.ini",
        format: Format::Ini,
        values: &[
            ("UseVsync", "False"), ("MotionBlur", "False"), ("DynamicShadows", "False"), ("LightShafts", "False"),
            ("Bloom", "False"), ("DepthOfField", "False"), ("AmbientOcclusion", "False"), ("LensFlares", "False"),
            ("Distortion", "False"), ("bAllowLightShafts", "False"),
        ],
        blurb: "V-Sync, motion blur, shadows, bloom and the other effects off. Texture detail untouched.",
    },
    Profile {
        id: "minecraft",
        name: "Minecraft (Java)",
        matches: &["minecraft"],
        procs: &["javaw.exe"],
        base: Base::AppData,
        file: r".minecraft\options.txt",
        format: Format::Colon,
        values: &[
            ("graphicsMode", "0"), ("renderDistance", "8"), ("simulationDistance", "6"), ("entityShadows", "false"),
            ("particles", "2"), ("enableVsync", "false"), ("maxFps", "260"), ("ao", "false"), ("biomeBlendRadius", "0"),
            ("renderClouds", "\"false\""), ("entityDistanceScaling", "0.5"),
        ],
        blurb: "Fast graphics, 8 chunk render distance, smooth lighting, clouds and V-Sync off. Resource packs untouched.",
    },
];

pub fn profile(id: &str) -> Option<&'static Profile> {
    PROFILES.iter().find(|p| p.id == id)
}

/// The preset for a game in the library, by its name.
pub fn for_game(name: &str) -> Option<&'static Profile> {
    let lower = name.to_ascii_lowercase();
    PROFILES.iter().find(|p| p.matches.iter().any(|m| lower.contains(m)))
}

fn base_dir(base: Base) -> Option<PathBuf> {
    let env = |k: &str| std::env::var_os(k).map(PathBuf::from);
    match base {
        Base::LocalAppData => env("LOCALAPPDATA"),
        Base::AppData => env("APPDATA"),
        Base::UserProfile => env("USERPROFILE"),
        Base::Documents => crate::fivem::gta::documents_dirs().into_iter().find(|d| d.is_dir()),
    }
}

/// The game's settings file, if it exists (the game creates it on first launch).
pub fn settings_path(p: &Profile) -> Option<PathBuf> {
    let path = base_dir(p.base)?.join(p.file);
    path.is_file().then_some(path)
}

/// Replaces the values of settings that exist. Returns the new text and how many changed.
pub fn apply_to(text: &str, format: Format, values: &[(&str, &str)]) -> (String, usize) {
    let mut changed = 0;
    let mut out = String::with_capacity(text.len());
    for line in text.split_inclusive('\n') {
        let (body, end) = match line.strip_suffix("\r\n") {
            Some(b) => (b, "\r\n"),
            None => match line.strip_suffix('\n') {
                Some(b) => (b, "\n"),
                None => (line, ""),
            },
        };
        let mut new_body = None;
        for (key, value) in values {
            if let Some((start, len)) = value_span(body, format, key) {
                if &body[start..start + len] != *value {
                    let mut b = body.to_string();
                    b.replace_range(start..start + len, value);
                    new_body = Some(b);
                    changed += 1;
                }
                break;
            }
        }
        out.push_str(new_body.as_deref().unwrap_or(body));
        out.push_str(end);
    }
    (out, changed)
}

/// Where a setting's value sits in one line: (start, length).
fn value_span(line: &str, format: Format, key: &str) -> Option<(usize, usize)> {
    let lead = line.len() - line.trim_start().len();
    let rest = &line[lead..];
    match format {
        Format::Ini | Format::Colon => {
            let sep = if format == Format::Ini { '=' } else { ':' };
            let after = rest.strip_prefix(key)?.strip_prefix(sep)?;
            let start = line.len() - after.len();
            Some((start, after.trim_end().len()))
        }
        Format::Quoted => {
            let after = rest.strip_prefix('"')?.strip_prefix(key)?.strip_prefix('"')?;
            let open = after.find('"')?;
            if !after[..open].trim().is_empty() {
                return None;
            }
            let inner = &after[open + 1..];
            let close = inner.find('"')?;
            let start = line.len() - inner.len();
            Some((start, close))
        }
    }
}

/// True when every setting the file has already matches the preset.
pub fn is_applied(text: &str, p: &Profile) -> bool {
    apply_to(text, p.format, p.values).1 == 0
}

/// Backs the file up, then applies the preset. Returns how many settings changed.
pub fn apply(path: &Path, backups: &Path, p: &Profile) -> Result<usize> {
    let text = fs::read_to_string(path).map_err(|e| HubError::io(&format!("Couldn't read {}'s settings", p.name), e))?;
    let (new_text, changed) = apply_to(&text, p.format, p.values);
    if changed == 0 {
        return Ok(0);
    }
    fs::create_dir_all(backups).map_err(|e| HubError::io("Couldn't create the backup folder", e))?;
    let ext = path.extension().map(|e| e.to_string_lossy().to_string()).unwrap_or_else(|| "txt".into());
    fs::copy(path, backups.join(format!("settings-{}.{ext}", crate::now_secs()))).map_err(|e| HubError::io("Couldn't back up the settings", e))?;
    prune(backups, 10);
    write_keeping_readonly(path, &new_text).map_err(|e| HubError::io(&format!("Couldn't save {}'s settings", p.name), e))?;
    Ok(changed)
}

/// Some games' settings are set read-only (on purpose, so the game can't change
/// them). Write anyway and put the read-only flag back.
fn write_keeping_readonly(path: &Path, text: &str) -> std::io::Result<()> {
    let mut perms = fs::metadata(path)?.permissions();
    let was_readonly = perms.readonly();
    if was_readonly {
        #[allow(clippy::permissions_set_readonly_false)]
        perms.set_readonly(false);
        fs::set_permissions(path, perms.clone())?;
    }
    let result = fs::write(path, text);
    if was_readonly {
        perms.set_readonly(true);
        let _ = fs::set_permissions(path, perms);
    }
    result
}

fn backups_in(backups: &Path) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = fs::read_dir(backups)
        .map(|d| d.flatten().map(|e| e.path()).filter(|p| p.file_name().is_some_and(|n| n.to_string_lossy().starts_with("settings-"))).collect())
        .unwrap_or_default();
    files.sort();
    files
}

fn prune(backups: &Path, keep: usize) {
    let files = backups_in(backups);
    for old in &files[..files.len().saturating_sub(keep)] {
        let _ = fs::remove_file(old);
    }
}

pub fn has_backup(backups: &Path) -> bool {
    !backups_in(backups).is_empty()
}

/// Puts the newest backup back.
pub fn restore(path: &Path, backups: &Path) -> Result<()> {
    let newest = backups_in(backups).pop().ok_or_else(|| HubError::msg("No backup yet."))?;
    let text = fs::read_to_string(&newest).map_err(|e| HubError::io("Couldn't read the backup", e))?;
    write_keeping_readonly(path, &text).map_err(|e| HubError::io("Couldn't put the settings back", e))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_preset_touches_textures() {
        for p in PROFILES {
            for (key, _) in p.values {
                let k = key.to_ascii_lowercase();
                assert!(!k.contains("texture") && !k.contains("stream_memory") && !k.contains("mipmap"), "{} touches {key}", p.id);
            }
        }
    }

    #[test]
    fn ini_changes_only_existing_keys_and_keeps_line_endings() {
        let ini = "[ScalabilityGroups]\r\nsg.ShadowQuality=3\r\nsg.TextureQuality=3\r\n[Other]\r\nbUseVSync=True\r\n";
        let p = profile("fortnite").unwrap();
        let (out, changed) = apply_to(ini, p.format, p.values);
        assert_eq!(changed, 2);
        assert_eq!(out, "[ScalabilityGroups]\r\nsg.ShadowQuality=0\r\nsg.TextureQuality=3\r\n[Other]\r\nbUseVSync=False\r\n");
        assert!(is_applied(&out, p));
        assert!(!out.contains("bMotionBlur"), "missing keys are never added");
    }

    #[test]
    fn similar_key_names_are_not_mixed_up() {
        // "LightShafts" must not match "bAllowLightShafts", and vice versa.
        let ini = "bAllowLightShafts=True\nLightShafts=True\n";
        let (out, _) = apply_to(ini, Format::Ini, &[("LightShafts", "False")]);
        assert_eq!(out, "bAllowLightShafts=True\nLightShafts=False\n");
    }

    #[test]
    fn colon_and_quoted_formats() {
        let mc = "version:3465\nrenderDistance:16\nresourcePacks:[\"vanilla\"]\nenableVsync:true";
        let p = profile("minecraft").unwrap();
        let (out, changed) = apply_to(mc, p.format, p.values);
        assert_eq!(changed, 2);
        assert_eq!(out, "version:3465\nrenderDistance:8\nresourcePacks:[\"vanilla\"]\nenableVsync:false");

        let apex = "\"VideoConfig\"\n{\n\t\"setting.csm_enabled\"\t\t\"1\"\n\t\"setting.stream_memory\"\t\t\"3000000\"\n}\n";
        let p = profile("apex").unwrap();
        let (out, changed) = apply_to(apex, p.format, p.values);
        assert_eq!(changed, 1);
        assert!(out.contains("\t\"setting.csm_enabled\"\t\t\"0\"\n"));
        assert!(out.contains("\"3000000\""));
    }

    #[test]
    fn games_are_matched_by_name() {
        assert_eq!(for_game("Apex Legends™").map(|p| p.id), Some("apex"));
        assert_eq!(for_game("Rocket League®").map(|p| p.id), Some("rocket-league"));
        assert!(for_game("Grand Theft Auto V").is_none());
    }

    #[test]
    fn apply_backs_up_and_restore_puts_it_back() {
        let dir = std::env::temp_dir().join(format!("wain-fps-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let file = dir.join("TASystemSettings.ini");
        let before = "[SystemSettings]\nMotionBlur=True\nTextureDetail=3\n";
        fs::write(&file, before).unwrap();
        let p = profile("rocket-league").unwrap();
        assert_eq!(apply(&file, &dir.join("bak"), p).unwrap(), 1);
        assert_eq!(fs::read_to_string(&file).unwrap(), "[SystemSettings]\nMotionBlur=False\nTextureDetail=3\n");
        assert_eq!(apply(&file, &dir.join("bak"), p).unwrap(), 0, "second apply changes nothing and adds no backup");
        restore(&file, &dir.join("bak")).unwrap();
        assert_eq!(fs::read_to_string(&file).unwrap(), before);
        let _ = fs::remove_dir_all(&dir);
    }
}
