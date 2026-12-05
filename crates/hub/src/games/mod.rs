//! Game library: Steam + Epic + games Ray adds himself.

pub mod epic;
pub mod pick;
pub mod profiles;
pub mod steam;

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Source {
    Steam,
    Epic,
    Custom,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Game {
    /// "steam:271590", "epic:Fortnite", "custom:<path>".
    pub id: String,
    pub source: Source,
    pub name: String,
    pub install_dir: PathBuf,
    pub size: u64,
    pub last_played: Option<i64>,
    pub playtime_mins: Option<u64>,
    /// Local cover image (Steam's own cache). None = gradient + initials.
    pub cover: Option<PathBuf>,
    /// What to open to play: a steam://, Epic link or an .exe path.
    pub launch: String,
}

/// A game Ray added by picking an .exe.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct CustomGame {
    pub name: String,
    pub exe: PathBuf,
}

impl CustomGame {
    pub fn to_game(&self) -> Game {
        Game {
            id: format!("custom:{}", self.exe.to_string_lossy().to_ascii_lowercase()),
            source: Source::Custom,
            name: self.name.clone(),
            install_dir: self.exe.parent().map(PathBuf::from).unwrap_or_default(),
            size: 0,
            last_played: None,
            playtime_mins: None,
            cover: None,
            launch: self.exe.to_string_lossy().to_string(),
        }
    }
}

/// Played time tracked by BPZ Hub itself (for games Steam doesn't track).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayLog {
    /// game id -> (last played, minutes)
    pub games: std::collections::BTreeMap<String, (i64, u64)>,
}

impl PlayLog {
    pub fn add(&mut self, game_id: &str, ended: i64, minutes: u64) {
        let entry = self.games.entry(game_id.to_string()).or_insert((0, 0));
        entry.0 = entry.0.max(ended);
        entry.1 += minutes;
    }
    /// Fills in last played / playtime where the launcher didn't.
    pub fn apply(&self, games: &mut [Game]) {
        for game in games {
            if let Some((last, mins)) = self.games.get(&game.id) {
                if game.last_played.is_none_or(|l| l < *last) {
                    game.last_played = Some(*last);
                }
                if game.source != Source::Steam {
                    game.playtime_mins = Some(game.playtime_mins.unwrap_or(0) + mins);
                }
            }
        }
    }
}

/// Sorted by most recently played, then name.
pub fn sort(games: &mut [Game]) {
    games.sort_by(|a, b| b.last_played.unwrap_or(0).cmp(&a.last_played.unwrap_or(0)).then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase())));
}
