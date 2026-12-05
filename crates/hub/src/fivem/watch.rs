//! Restart watch, crew radar and "your week" from what BPZ Hub observes.

use serde::{Deserialize, Serialize};

const DAY: i64 = 86_400;
const KEEP_SECS: i64 = 28 * DAY;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Observation {
    pub at: i64,
    pub online: bool,
    pub players: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ServerEvent {
    WentDown,
    CameBack { down_secs: i64 },
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ServerHistory {
    /// Player counts, one per 5 minutes or on change (4 weeks).
    pub samples: Vec<Observation>,
    /// When the server went down (restarts).
    pub restarts: Vec<i64>,
    pub last: Option<Observation>,
}

impl ServerHistory {
    pub fn record(&mut self, obs: Observation) -> Option<ServerEvent> {
        let event = match self.last {
            Some(prev) if prev.online && !obs.online => {
                self.restarts.push(obs.at);
                Some(ServerEvent::WentDown)
            }
            Some(prev) if !prev.online && obs.online => {
                let down_at = self.restarts.last().copied().unwrap_or(prev.at);
                Some(ServerEvent::CameBack { down_secs: obs.at - down_at })
            }
            _ => None,
        };
        let changed = self.samples.last().is_none_or(|s| s.online != obs.online || obs.at - s.at >= 300);
        if changed {
            self.samples.push(obs);
        }
        self.last = Some(obs);
        let cutoff = obs.at - KEEP_SECS;
        self.samples.retain(|s| s.at >= cutoff);
        self.restarts.retain(|t| *t >= cutoff);
        event
    }
}

/// Usual restart times (minutes after local midnight) seen on 2+ different days.
pub fn restart_schedule(restarts: &[i64], utc_offset: i64) -> Vec<u32> {
    let mut times: Vec<(i64, u32)> = restarts.iter().map(|t| ((t + utc_offset).div_euclid(DAY), ((t + utc_offset).rem_euclid(DAY) / 60) as u32)).collect();
    times.sort_by_key(|(_, m)| *m);
    let mut schedule = Vec::new();
    let mut i = 0;
    while i < times.len() {
        let mut j = i;
        while j + 1 < times.len() && times[j + 1].1 - times[i].1 <= 15 {
            j += 1;
        }
        let cluster = &times[i..=j];
        let mut days: Vec<i64> = cluster.iter().map(|(d, _)| *d).collect();
        days.dedup();
        days.sort();
        days.dedup();
        if days.len() >= 2 {
            let mut minutes: Vec<u32> = cluster.iter().map(|(_, m)| *m).collect();
            minutes.sort();
            schedule.push(minutes[minutes.len() / 2]);
        }
        i = j + 1;
    }
    schedule
}

/// Next expected restart (seconds since 1970) after `now`.
pub fn next_restart(schedule: &[u32], now: i64, utc_offset: i64) -> Option<i64> {
    let local = now + utc_offset;
    let midnight = local - local.rem_euclid(DAY);
    schedule
        .iter()
        .flat_map(|m| [midnight + *m as i64 * 60, midnight + DAY + *m as i64 * 60])
        .filter(|t| *t > local)
        .min()
        .map(|t| t - utc_offset)
}

/// Crew members on the server (case-insensitive, ignores colour codes).
pub fn crew_online(players: &[super::server::Player], crew: &[String]) -> Vec<String> {
    crew.iter()
        .filter(|c| players.iter().any(|p| p.name.trim().eq_ignore_ascii_case(c.trim())))
        .cloned()
        .collect()
}

pub fn newly_joined(before: &[String], now: &[String]) -> Vec<String> {
    now.iter().filter(|n| !before.contains(n)).cloned().collect()
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Session {
    pub start: i64,
    pub end: i64,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Week {
    pub hours: f64,
    pub sessions: usize,
    pub longest_mins: i64,
    /// Days in a row (up to today) with a session.
    pub streak: u32,
    /// Hours per day, Monday first.
    pub per_day: [f64; 7],
}

/// "Your Metro week" from FiveM play sessions.
pub fn week(sessions: &[Session], now: i64, utc_offset: i64) -> Week {
    let local_day = |t: i64| (t + utc_offset).div_euclid(DAY);
    let today = local_day(now);
    // 1970-01-01 was a Thursday: Monday-based weekday = (day + 3) % 7.
    let weekday = (today + 3).rem_euclid(7);
    let monday = today - weekday;
    let mut per_day = [0.0; 7];
    let mut count = 0;
    let mut longest = 0;
    for s in sessions {
        let d = local_day(s.start);
        if d >= monday && d <= today {
            per_day[(d - monday) as usize] += (s.end - s.start) as f64 / 3600.0;
            count += 1;
            longest = longest.max((s.end - s.start) / 60);
        }
    }
    let mut days: Vec<i64> = sessions.iter().map(|s| local_day(s.start)).collect();
    days.sort();
    days.dedup();
    let mut streak = 0;
    let mut day = today;
    if !days.contains(&day) {
        day -= 1;
    }
    while days.contains(&day) {
        streak += 1;
        day -= 1;
    }
    Week { hours: per_day.iter().sum(), sessions: count, longest_mins: longest, streak, per_day }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn records_restarts_and_comebacks() {
        let mut h = ServerHistory::default();
        assert_eq!(h.record(Observation { at: 0, online: true, players: 200 }), None);
        assert_eq!(h.record(Observation { at: 60, online: false, players: 0 }), Some(ServerEvent::WentDown));
        assert_eq!(h.record(Observation { at: 400, online: true, players: 5 }), Some(ServerEvent::CameBack { down_secs: 340 }));
        assert_eq!(h.restarts, vec![60]);
    }

    #[test]
    fn learns_a_daily_restart_time() {
        // 6:00 am local (UTC+10) on three days, plus one random blip.
        let off = 10 * 3600;
        let at = |day: i64, min: i64| day * DAY + min * 60 - off;
        let restarts = vec![at(100, 360), at(101, 362), at(102, 358), at(101, 900)];
        assert_eq!(restart_schedule(&restarts, off), vec![360]);
        let now = at(103, 345);
        assert_eq!(next_restart(&[360], now, off), Some(at(103, 360)));
        assert_eq!(next_restart(&[360], at(103, 361), off), Some(at(104, 360)));
    }

    #[test]
    fn crew_and_week() {
        use super::super::server::Player;
        let players = vec![Player { name: "Jonno".into(), id: 1, ping: 20 }, Player { name: "Kez".into(), id: 2, ping: 40 }];
        let crew = vec!["jonno".to_string(), "Maz".to_string()];
        assert_eq!(crew_online(&players, &crew), vec!["jonno"]);
        assert_eq!(newly_joined(&["a".into()], &["a".into(), "b".into()]), vec!["b"]);
        // Day 18995 since 1970 is a Monday ((18995 + 3) % 7 == 0).
        let mon = 18_995 * DAY;
        let sessions = vec![
            Session { start: mon + 3600, end: mon + 3 * 3600 },
            Session { start: mon + DAY + 100, end: mon + DAY + 1900 },
            Session { start: mon - 7 * DAY, end: mon - 7 * DAY + 3600 },
        ];
        let w = week(&sessions, mon + DAY + 5000, 0);
        assert_eq!(w.sessions, 2);
        assert_eq!(w.longest_mins, 120);
        assert_eq!(w.streak, 2);
        assert!((w.per_day[0] - 2.0).abs() < 1e-9);
        assert!((w.hours - 2.5).abs() < 1e-9);
    }
}
