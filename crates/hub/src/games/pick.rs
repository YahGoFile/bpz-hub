//! "Pick for me": suggests one game for tonight, with the reason in words.

use super::Game;
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Pick {
    pub game_id: String,
    pub reason: String,
}

const DAY: i64 = 86_400;

/// Scores games you like (playtime) that you haven't played for a few days.
/// `crew_on` lets FiveM/GTA win when friends are online. `seed` varies it per press.
pub fn pick(games: &[Game], now: i64, crew_on: usize, seed: u64) -> Option<Pick> {
    let mut best: Option<(f64, &Game, String)> = None;
    for (i, game) in games.iter().enumerate() {
        let hours = game.playtime_mins.unwrap_or(0) as f64 / 60.0;
        let days = game.last_played.map(|l| ((now - l).max(0) / DAY) as f64);
        let mut score = (hours + 1.0).ln() * 2.0;
        let mut reason = match days {
            Some(d) if d < 1.0 => {
                score -= 1.5;
                "You played it today, but it's your go-to.".to_string()
            }
            Some(d) if d <= 14.0 => {
                score += 2.0;
                format!("Last played {} days ago and you've put {:.0} hours in.", d as i64, hours)
            }
            Some(d) => {
                score += 1.0 + (d / 60.0).min(1.0);
                format!("You haven't touched it in {} days. Time for a comeback?", d as i64)
            }
            None => {
                score += 0.5;
                "Installed and never played here yet.".to_string()
            }
        };
        let is_gta = game.name.to_lowercase().contains("grand theft auto");
        if is_gta && crew_on > 0 {
            score += 4.0;
            reason = format!("{crew_on} of your crew {} on your server right now.", if crew_on == 1 { "is" } else { "are" });
        }
        // Small per-press wobble so "pick again" gives something different.
        let wobble = ((seed.wrapping_mul(6364136223846793005).wrapping_add(i as u64 * 1442695040888963407)) >> 33) % 1000;
        score += wobble as f64 / 1000.0 * 1.5;
        if best.as_ref().is_none_or(|(b, _, _)| score > *b) {
            best = Some((score, game, reason));
        }
    }
    best.map(|(_, g, reason)| Pick { game_id: g.id.clone(), reason })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::games::Source;

    fn game(id: &str, name: &str, days_ago: Option<i64>, hours: u64) -> Game {
        Game {
            id: id.into(),
            source: Source::Steam,
            name: name.into(),
            install_dir: Default::default(),
            size: 0,
            last_played: days_ago.map(|d| 1_000_000_000 - d * DAY),
            playtime_mins: Some(hours * 60),
            cover: None,
            launch: String::new(),
        }
    }

    #[test]
    fn crew_online_makes_gta_the_pick() {
        let games = vec![game("a", "Rocket League", Some(5), 300), game("b", "Grand Theft Auto V", Some(0), 900)];
        let p = pick(&games, 1_000_000_000, 3, 1).unwrap();
        assert_eq!(p.game_id, "b");
        assert!(p.reason.contains("3 of your crew are"));
    }

    #[test]
    fn prefers_loved_games_not_played_lately() {
        let games = vec![game("a", "Loved", Some(6), 400), game("b", "Meh", Some(6), 1), game("c", "Today", Some(0), 400)];
        let p = pick(&games, 1_000_000_000, 0, 7).unwrap();
        assert_eq!(p.game_id, "a");
        assert!(pick(&[], 0, 0, 0).is_none());
    }
}
