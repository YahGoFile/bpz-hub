//! Smart Mix: apps in priority groups. While a higher group makes sound, the
//! groups below it are turned down; they come back up 1.5 s after it goes quiet.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SmartMixConfig {
    pub enabled: bool,
    /// Highest priority first; exe names, any case.
    pub groups: Vec<Group>,
    /// Lower groups go to this share of their volume (0.0-1.0).
    pub duck_to: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Group {
    pub name: String,
    pub apps: Vec<String>,
}

impl Default for SmartMixConfig {
    fn default() -> Self {
        SmartMixConfig {
            enabled: false,
            groups: vec![
                Group { name: "Voice".into(), apps: vec!["discord.exe".into(), "teamspeak.exe".into(), "ts3client_win64.exe".into(), "mumble.exe".into()] },
                Group { name: "Game".into(), apps: vec!["gta5.exe".into(), "fivem_b3095_gtaprocess.exe".into(), "fivem_b2944_gtaprocess.exe".into(), "fivem_gtaprocess.exe".into()] },
                Group { name: "Music".into(), apps: vec!["spotify.exe".into(), "chrome.exe".into(), "msedge.exe".into(), "firefox.exe".into()] },
            ],
            duck_to: 0.3,
        }
    }
}

pub const LOUD: f32 = 0.02;
pub const HOLD_MS: u64 = 1500;

/// Which group an exe belongs to. FiveM's game process name includes the build, so it matches by pattern.
pub fn group_of(config: &SmartMixConfig, exe: &str) -> Option<usize> {
    let exe = exe.to_ascii_lowercase();
    config.groups.iter().position(|g| {
        g.apps.iter().any(|a| {
            let a = a.to_ascii_lowercase();
            a == exe || (a.starts_with("fivem_") && exe.starts_with("fivem_") && exe.contains("gtaprocess"))
        })
    })
}

#[derive(Debug, Default)]
pub struct SmartMix {
    /// pid -> volume before ducking
    originals: HashMap<u32, f32>,
    /// Group currently "talking" and when it was last loud.
    active: Option<(usize, u64)>,
}

/// (pid, exe, peak, current volume) per app.
pub type Live<'a> = (u32, &'a str, f32, f32);

impl SmartMix {
    /// Volume changes to make now: (pid, new volume).
    pub fn step(&mut self, config: &SmartMixConfig, apps: &[Live], now_ms: u64) -> Vec<(u32, f32)> {
        if !config.enabled {
            return self.release_all();
        }
        let loudest = apps.iter().filter(|(_, _, peak, _)| *peak >= LOUD).filter_map(|(_, exe, _, _)| group_of(config, exe)).min();
        self.active = match (loudest, self.active) {
            (Some(g), Some((a, _))) if g > a => self.active.filter(|(_, t)| now_ms.saturating_sub(*t) < HOLD_MS).or(Some((g, now_ms))),
            (Some(g), _) => Some((g, now_ms)),
            (None, Some((_, t))) if now_ms.saturating_sub(t) < HOLD_MS => self.active,
            (None, _) => None,
        };
        let mut changes = Vec::new();
        for (pid, exe, _, volume) in apps {
            let should_duck = match (self.active, group_of(config, exe)) {
                (Some((a, _)), Some(g)) => g > a,
                _ => false,
            };
            match (should_duck, self.originals.get(pid).copied()) {
                (true, None) => {
                    self.originals.insert(*pid, *volume);
                    changes.push((*pid, volume * config.duck_to));
                }
                (false, Some(original)) => {
                    self.originals.remove(pid);
                    changes.push((*pid, original));
                }
                _ => {}
            }
        }
        // Apps that closed while ducked: forget them.
        self.originals.retain(|pid, _| apps.iter().any(|(p, ..)| p == pid));
        changes
    }

    /// Puts every ducked app back (Smart Mix turned off or app closing).
    pub fn release_all(&mut self) -> Vec<(u32, f32)> {
        self.active = None;
        self.originals.drain().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg() -> SmartMixConfig {
        SmartMixConfig { enabled: true, ..Default::default() }
    }

    #[test]
    fn voice_ducks_game_and_music_then_releases() {
        let mut m = SmartMix::default();
        let c = cfg();
        let talking = [(1, "Discord.exe", 0.3, 1.0), (2, "FiveM_b3095_GTAProcess.exe", 0.5, 0.8), (3, "Spotify.exe", 0.4, 0.5)];
        let changes = m.step(&c, &talking, 0);
        assert_eq!(changes, vec![(2, 0.8 * 0.3), (3, 0.5 * 0.3)]);
        assert!(m.step(&c, &talking, 100).is_empty(), "no repeats while still ducked");
        let quiet = [(1, "Discord.exe", 0.0, 1.0), (2, "FiveM_b3095_GTAProcess.exe", 0.5, 0.24), (3, "Spotify.exe", 0.4, 0.15)];
        assert!(m.step(&c, &quiet, 1000).is_empty(), "held for 1.5 s");
        let back = m.step(&c, &quiet, 1000 + HOLD_MS + 1);
        assert_eq!(back, vec![(2, 0.8)], "game comes back; music stays down because the game is playing");
    }

    #[test]
    fn off_restores_everything() {
        let mut m = SmartMix::default();
        let mut c = cfg();
        m.step(&c, &[(1, "discord.exe", 0.5, 1.0), (3, "spotify.exe", 0.5, 0.6)], 0);
        c.enabled = false;
        assert_eq!(m.step(&c, &[], 10), vec![(3, 0.6)]);
        assert_eq!(group_of(&cfg(), "FiveM_b9999_GTAProcess.exe"), Some(1));
        assert_eq!(group_of(&cfg(), "notepad.exe"), None);
    }
}
