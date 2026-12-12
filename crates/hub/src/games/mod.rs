//! Game library: Steam + Epic + games Ray adds himself.

pub mod epic;
pub mod fps;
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

/// Played time tracked by Wain Hub itself (for games Steam doesn't track).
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

/// One play session of any game (logged by the watcher).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct GameSession {
    pub game_id: String,
    pub name: String,
    pub start: i64,
    pub end: i64,
}

/// "Your week in games": the shareable weekly wrap.
#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Wrap {
    pub week_start: i64,
    pub hours: f64,
    pub sessions: usize,
    pub games_played: usize,
    pub top_game: Option<(String, f64)>,
    pub longest: Option<(String, i64)>,
    pub fivem_hours: f64,
    pub per_day: [f64; 7],
}

pub fn wrap(games: &[GameSession], fivem: &[crate::fivem::watch::Session], now: i64, utc_offset: i64) -> Wrap {
    const DAY: i64 = 86_400;
    let day_of = |t: i64| (t + utc_offset).div_euclid(DAY);
    let today = day_of(now);
    let monday = today - (today + 3).rem_euclid(7);
    let this_week = |t: i64| day_of(t) >= monday && day_of(t) <= today;
    // FiveM sessions count as "FiveM"; GTA V's own sessions overlap them, so skip GTA while FiveM ran.
    let mut all: Vec<GameSession> = fivem
        .iter()
        .map(|s| GameSession { game_id: "fivem".into(), name: "FiveM".into(), start: s.start, end: s.end })
        .collect();
    all.extend(games.iter().filter(|g| !(g.name.to_lowercase().contains("grand theft auto") && fivem.iter().any(|f| f.start < g.end && g.start < f.end))).cloned());
    let week: Vec<&GameSession> = all.iter().filter(|s| this_week(s.start)).collect();
    let mut per_day = [0.0; 7];
    let mut per_game: std::collections::BTreeMap<&str, f64> = Default::default();
    for s in &week {
        let h = (s.end - s.start).max(0) as f64 / 3600.0;
        per_day[(day_of(s.start) - monday) as usize] += h;
        *per_game.entry(s.name.as_str()).or_default() += h;
    }
    Wrap {
        week_start: monday * DAY - utc_offset,
        hours: per_day.iter().sum(),
        sessions: week.len(),
        games_played: per_game.len(),
        top_game: per_game.iter().max_by(|a, b| a.1.total_cmp(b.1)).map(|(n, h)| (n.to_string(), *h)),
        longest: week.iter().max_by_key(|s| s.end - s.start).map(|s| (s.name.clone(), (s.end - s.start) / 60)),
        fivem_hours: per_game.get("FiveM").copied().unwrap_or(0.0),
        per_day,
    }
}

#[cfg(test)]
mod wrap_tests {
    use super::*;
    use crate::fivem::watch::Session;

    #[test]
    fn sums_the_week_without_double_counting_gta() {
        let mon = 18_995 * 86_400;
        let fivem = vec![Session { start: mon + 3600, end: mon + 4 * 3600 }];
        let games = vec![
            GameSession { game_id: "steam:271590".into(), name: "Grand Theft Auto V".into(), start: mon + 3600, end: mon + 4 * 3600 },
            GameSession { game_id: "epic:Sugar".into(), name: "Rocket League".into(), start: mon + 86_400, end: mon + 86_400 + 3600 },
            GameSession { game_id: "x".into(), name: "Old".into(), start: mon - 86_400, end: mon - 3600 },
        ];
        let w = wrap(&games, &fivem, mon + 2 * 86_400, 0);
        assert_eq!(w.sessions, 2);
        assert!((w.hours - 4.0).abs() < 1e-9);
        assert_eq!(w.top_game.as_ref().unwrap().0, "FiveM");
        assert_eq!(w.longest.as_ref().unwrap().1, 180);
        assert_eq!(w.games_played, 2);
        assert!((w.per_day[1] - 1.0).abs() < 1e-9);
    }
}
