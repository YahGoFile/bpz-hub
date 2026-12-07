//! Restart watch, crew radar and "your week" from what Wain Hub observes.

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

/// Is there room to join? (Unknown max = can't tell, so no.)
pub fn slot_open(online: bool, players: u32, max_players: u32) -> bool {
    online && max_players > 0 && players < max_players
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

/// "Your FiveM week" from FiveM play sessions.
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

/// Average players by weekday (Monday first) and hour, from 4 weeks of samples.
#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Heatmap {
    /// [weekday][hour] average players, None where nothing was seen.
    pub cells: Vec<Vec<Option<f64>>>,
    pub quietest: Option<String>,
    pub busiest: Option<String>,
}

const WEEKDAYS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];

fn hour_label(h: usize) -> String {
    match h {
        0 => "12 am".into(),
        12 => "12 pm".into(),
        h if h < 12 => format!("{h} am"),
        h => format!("{} pm", h - 12),
    }
}

pub fn heatmap(samples: &[Observation], utc_offset: i64) -> Heatmap {
    let mut sum = [[0f64; 24]; 7];
    let mut count = [[0u32; 24]; 7];
    for s in samples.iter().filter(|s| s.online) {
        let local = s.at + utc_offset;
        let day = ((local.div_euclid(DAY) + 3).rem_euclid(7)) as usize;
        let hour = (local.rem_euclid(DAY) / 3600) as usize;
        sum[day][hour] += s.players as f64;
        count[day][hour] += 1;
    }
    let cells: Vec<Vec<Option<f64>>> = (0..7).map(|d| (0..24).map(|h| (count[d][h] > 0).then(|| sum[d][h] / count[d][h] as f64)).collect()).collect();
    let mut seen: Vec<(usize, usize, f64)> = Vec::new();
    for (d, row) in cells.iter().enumerate() {
        for (h, v) in row.iter().enumerate() {
            if let Some(v) = v {
                seen.push((d, h, *v));
            }
        }
    }
    let describe = |(d, h, v): (usize, usize, f64)| format!("{} {} (about {} players)", WEEKDAYS[d], hour_label(h), v.round());
    let quietest = seen.iter().copied().min_by(|a, b| a.2.total_cmp(&b.2)).map(describe);
    let busiest = seen.iter().copied().max_by(|a, b| a.2.total_cmp(&b.2)).map(describe);
    Heatmap { cells, quietest, busiest }
}

/// Times the server came back online (from the samples).
pub fn comebacks(samples: &[Observation]) -> Vec<i64> {
    samples.windows(2).filter(|w| !w[0].online && w[1].online).map(|w| w[1].at).collect()
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Badge {
    pub id: String,
    pub name: String,
    pub how: String,
    pub earned: bool,
    /// Progress text, e.g. "3 of 7 days".
    pub progress: Option<String>,
}

/// Fun unlocks from play sessions, restarts and crash-free days.
pub fn badges(sessions: &[Session], comebacks: &[i64], days_since_crash: Option<i64>, now: i64, utc_offset: i64) -> Vec<Badge> {
    let b = |id: &str, name: &str, how: &str, earned: bool, progress: Option<String>| Badge { id: id.into(), name: name.into(), how: how.into(), earned, progress };
    let first_in = sessions.iter().any(|s| comebacks.iter().any(|c| s.start >= *c && s.start - c <= 120));
    let night_owl = sessions.iter().any(|s| {
        let hour = |t: i64| (t + utc_offset).rem_euclid(DAY) / 3600;
        (s.end - s.start) >= 1800 && (hour(s.start) < 4 || hour(s.end - 1) < 4 || (s.end - s.start) >= DAY)
    });
    let longest = sessions.iter().map(|s| s.end - s.start).max().unwrap_or(0);
    let streak = week(sessions, now, utc_offset).streak;
    let total_hours: f64 = sessions.iter().map(|s| (s.end - s.start) as f64 / 3600.0).sum();
    let clean = days_since_crash.unwrap_or(0);
    vec![
        b("first-in", "First in", "Join within 2 minutes of a server restart", first_in, None),
        b("night-owl", "Night owl", "Play past midnight for 30+ minutes", night_owl, None),
        b("marathon", "Marathon", "One session of 4 hours or more", longest >= 4 * 3600, Some(format!("Longest {} h {} min", longest / 3600, (longest % 3600) / 60))),
        b("streak", "On a roll", "Play 7 days in a row", streak >= 7, Some(format!("{} of 7 days", streak.min(7)))),
        b("regular", "Regular", "20 sessions", sessions.len() >= 20, Some(format!("{} of 20", sessions.len().min(20)))),
        b("century", "Century", "100 hours on FiveM", total_hours >= 100.0, Some(format!("{:.0} of 100 h", total_hours.min(100.0)))),
        b("clean-machine", "Clean machine", "7 days without a FiveM crash", clean >= 7, Some(format!("{} of 7 days", clean.min(7)))),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spots_a_free_slot() {
        assert!(slot_open(true, 127, 128));
        assert!(!slot_open(true, 128, 128));
        assert!(!slot_open(false, 10, 128));
        assert!(!slot_open(true, 0, 0));
    }

    #[test]
    fn heatmap_finds_busy_and_quiet_hours() {
        // Day 18995 is a Monday. Monday 9 pm busy, Monday 5 am quiet (UTC offset 0).
        let mon = 18_995 * DAY;
        let obs = |at: i64, players: u32| Observation { at, online: true, players };
        let samples = vec![obs(mon + 21 * 3600, 380), obs(mon + 21 * 3600 + 300, 390), obs(mon + 5 * 3600, 40), Observation { at: mon + 6 * 3600, online: false, players: 0 }];
        let h = heatmap(&samples, 0);
        assert_eq!(h.cells[0][21], Some(385.0));
        assert_eq!(h.cells[0][6], None, "offline time doesn't count");
        assert!(h.busiest.unwrap().starts_with("Mon 9 pm"));
        assert!(h.quietest.unwrap().starts_with("Mon 5 am"));
    }

    #[test]
    fn badges_unlock() {
        let mon = 18_995 * DAY;
        let samples = vec![Observation { at: mon, online: false, players: 0 }, Observation { at: mon + 600, online: true, players: 3 }];
        let back = comebacks(&samples);
        assert_eq!(back, vec![mon + 600]);
        let sessions = vec![Session { start: mon + 660, end: mon + 660 + 5 * 3600 }, Session { start: mon + DAY + 23 * 3600, end: mon + 2 * DAY + 3600 }];
        let list = badges(&sessions, &back, Some(9), mon + 2 * DAY + 4000, 0);
        let got = |id: &str| list.iter().find(|b| b.id == id).unwrap().earned;
        assert!(got("first-in") && got("marathon") && got("night-owl") && got("clean-machine"));
        assert!(!got("streak") && !got("regular"));
    }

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
