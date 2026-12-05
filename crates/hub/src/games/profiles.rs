//! Game profiles: set the PC up when a game starts, put it back when it closes.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct GameProfile {
    pub enabled: bool,
    /// Apps to close while playing (exe names, e.g. "chrome.exe").
    #[serde(default)]
    pub close_apps: Vec<String>,
    /// Power plan to switch to (GUID), restored afterwards.
    #[serde(default)]
    pub power_plan: Option<String>,
    /// Turn Smart Mix on while playing.
    #[serde(default)]
    pub smart_mix: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Profiles {
    /// game id -> profile
    pub games: BTreeMap<String, GameProfile>,
}

/// What was changed for a running game, so it can be put back exactly.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ActiveSession {
    pub game_id: String,
    pub game_name: String,
    pub started: i64,
    pub previous_plan: Option<String>,
    /// Apps closed for the game, with the exe to reopen them.
    pub closed: Vec<(String, Option<PathBuf>)>,
    pub smart_mix_was: Option<bool>,
}

/// Things to undo when the game closes, in order, as plain-English lines.
pub fn undo_summary(session: &ActiveSession) -> Vec<String> {
    let mut out = Vec::new();
    if session.previous_plan.is_some() {
        out.push("Power plan put back".to_string());
    }
    for (name, path) in &session.closed {
        if path.is_some() {
            out.push(format!("{name} reopened"));
        }
    }
    if session.smart_mix_was == Some(false) {
        out.push("Smart Mix turned off again".to_string());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summary_lists_only_what_changed() {
        let s = ActiveSession {
            game_id: "x".into(),
            game_name: "GTA".into(),
            started: 0,
            previous_plan: Some("guid".into()),
            closed: vec![("chrome.exe".into(), Some("C:\\c.exe".into())), ("gone.exe".into(), None)],
            smart_mix_was: Some(true),
        };
        assert_eq!(undo_summary(&s), vec!["Power plan put back", "chrome.exe reopened"]);
    }
}
