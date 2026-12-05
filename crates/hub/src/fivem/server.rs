//! Live server info from the FiveM server list (cfx.re), with the server's own
//! endpoints as a fallback for the player list.

use crate::error::{HubError, Result};
use serde::{Deserialize, Serialize};
use std::time::Duration;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Player {
    pub name: String,
    pub id: u32,
    pub ping: u32,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ServerStatus {
    pub code: String,
    pub online: bool,
    pub name: String,
    pub description: String,
    pub players: u32,
    pub max_players: u32,
    pub game_build: Option<String>,
    pub pure_level: u8,
    pub pure_note: Option<String>,
    pub endpoint: Option<String>,
    pub ping_ms: Option<f64>,
    /// None = the server hides its player list.
    pub player_list: Option<Vec<Player>>,
    pub resources: usize,
    pub checked_at: i64,
}

/// "cfx.re/join/abc123", "https://cfx.re/join/abc123" or "abc123" -> "abc123".
pub fn join_code(input: &str) -> Option<String> {
    let t = input.trim().trim_end_matches('/');
    let code = t.rsplit('/').next()?.trim();
    (code.len() >= 4 && code.len() <= 12 && code.chars().all(|c| c.is_ascii_alphanumeric())).then(|| code.to_ascii_lowercase())
}

/// FiveM names use ^0-^9 colour codes.
pub fn strip_colours(text: &str) -> String {
    let mut out = String::new();
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '^' && chars.peek().is_some_and(|n| n.is_ascii_digit()) {
            chars.next();
            continue;
        }
        out.push(c);
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn pure_note(level: u8) -> Option<String> {
    match level {
        1 => Some("Pure mode 1: only audio and graphics mods load. Car and weapon mods in your mods folder are ignored.".into()),
        2 => Some("Pure mode 2: this server blocks client mods. Switch to your Clean mod set before joining.".into()),
        _ => None,
    }
}

#[derive(Deserialize)]
struct ApiResponse {
    #[serde(rename = "Data")]
    data: ApiData,
}

#[derive(Deserialize)]
struct ApiData {
    #[serde(default)]
    clients: u32,
    #[serde(default, rename = "sv_maxclients")]
    max_a: Option<u32>,
    #[serde(default, rename = "svMaxclients")]
    max_b: Option<u32>,
    #[serde(default)]
    hostname: String,
    #[serde(default)]
    vars: std::collections::HashMap<String, serde_json::Value>,
    #[serde(default)]
    players: Vec<ApiPlayer>,
    #[serde(default, rename = "connectEndPoints")]
    endpoints: Vec<String>,
    #[serde(default)]
    resources: Vec<serde_json::Value>,
}

#[derive(Deserialize)]
struct ApiPlayer {
    #[serde(default)]
    name: String,
    #[serde(default)]
    id: u32,
    #[serde(default)]
    ping: u32,
}

pub fn parse_api(code: &str, json: &str, now: i64) -> Result<ServerStatus> {
    let api: ApiResponse = serde_json::from_str(json).map_err(|_| HubError::msg("The server list sent something unexpected. Try again in a minute."))?;
    let d = api.data;
    let var = |k: &str| d.vars.get(k).map(|v| v.as_str().map(String::from).unwrap_or_else(|| v.to_string()));
    let pure_level = var("sv_pureLevel").and_then(|v| v.trim_matches('"').parse().ok()).unwrap_or(0);
    let name = var("sv_projectName").map(|n| strip_colours(&n)).filter(|n| !n.is_empty()).unwrap_or_else(|| strip_colours(&d.hostname));
    Ok(ServerStatus {
        code: code.into(),
        online: true,
        name,
        description: var("sv_projectDesc").map(|n| strip_colours(&n)).unwrap_or_default(),
        players: d.clients,
        max_players: d.max_a.or(d.max_b).or_else(|| var("sv_maxClients").and_then(|v| v.parse().ok())).unwrap_or(0),
        game_build: var("sv_enforceGameBuild"),
        pure_level,
        pure_note: pure_note(pure_level),
        endpoint: d.endpoints.into_iter().find(|e| !e.starts_with("https://")),
        ping_ms: None,
        player_list: (!d.players.is_empty()).then(|| d.players.into_iter().map(|p| Player { name: strip_colours(&p.name), id: p.id, ping: p.ping }).collect()),
        resources: d.resources.len(),
        checked_at: now,
    })
}

/// Server list lookup + TCP ping. A server missing from the list counts as offline.
pub fn fetch(code: &str, known_name: Option<&str>) -> Result<ServerStatus> {
    let agent = crate::net::agent(8);
    let url = format!("https://servers-frontend.fivem.net/api/servers/single/{code}");
    let mut response = agent.get(&url).call().map_err(|e| HubError::msg(format!("Couldn't reach the FiveM server list: {e}")))?;
    let now = crate::now_secs();
    let status = response.status().as_u16();
    if status == 404 {
        return Ok(ServerStatus {
            code: code.into(),
            online: false,
            name: known_name.unwrap_or(code).into(),
            description: String::new(),
            players: 0,
            max_players: 0,
            game_build: None,
            pure_level: 0,
            pure_note: None,
            endpoint: None,
            ping_ms: None,
            player_list: None,
            resources: 0,
            checked_at: now,
        });
    }
    if status >= 400 {
        return Err(HubError::msg(format!("The FiveM server list answered {status}. Try again in a minute.")));
    }
    let body = response.body_mut().read_to_string().map_err(|e| HubError::msg(e.to_string()))?;
    let mut server = parse_api(code, &body, now)?;
    if let Some(endpoint) = server.endpoint.clone() {
        server.ping_ms = crate::net::ping::tcp_ping(&endpoint, Duration::from_secs(2));
        if server.player_list.is_none() {
            server.player_list = direct_players(&agent, &endpoint);
        }
    }
    Ok(server)
}

/// Some servers still answer /players.json directly.
fn direct_players(agent: &ureq::Agent, endpoint: &str) -> Option<Vec<Player>> {
    let mut r = agent.get(format!("http://{endpoint}/players.json")).call().ok()?;
    if r.status().as_u16() != 200 {
        return None;
    }
    let players: Vec<ApiPlayer> = serde_json::from_str(&r.body_mut().read_to_string().ok()?).ok()?;
    Some(players.into_iter().map(|p| Player { name: strip_colours(&p.name), id: p.id, ping: p.ping }).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn join_codes() {
        assert_eq!(join_code("https://cfx.re/join/AbC123").as_deref(), Some("abc123"));
        assert_eq!(join_code("cfx.re/join/x9y8z7/").as_deref(), Some("x9y8z7"));
        assert_eq!(join_code("abc"), None);
        assert_eq!(join_code("bad code!"), None);
    }

    #[test]
    fn parses_server_list_answer() {
        let json = r#"{"EndPoint":"abc123","Data":{"clients":212,"sv_maxclients":400,"hostname":"^1Metro ^7Networks  | Serious RP","resources":["a","b"],"vars":{"sv_enforceGameBuild":"3095","sv_pureLevel":"1","sv_projectName":"^4Metro Networks","sv_projectDesc":"Aussie RP"},"players":[{"name":"^2Ray","id":7,"ping":31}],"connectEndPoints":["https://cfx-proxy.example","203.0.113.9:30120"]}}"#;
        let s = parse_api("abc123", json, 5).unwrap();
        assert_eq!(s.name, "Metro Networks");
        assert_eq!((s.players, s.max_players), (212, 400));
        assert_eq!(s.game_build.as_deref(), Some("3095"));
        assert_eq!(s.pure_level, 1);
        assert!(s.pure_note.unwrap().contains("audio and graphics"));
        assert_eq!(s.endpoint.as_deref(), Some("203.0.113.9:30120"));
        assert_eq!(s.player_list.unwrap()[0].name, "Ray");
        assert_eq!(s.resources, 2);
        let hidden = r#"{"Data":{"clients":3,"svMaxclients":64,"hostname":"x","vars":{}}}"#;
        let h = parse_api("x", hidden, 0).unwrap();
        assert!(h.player_list.is_none());
        assert_eq!(h.max_players, 64);
        assert!(parse_api("x", "<html>", 0).is_err());
    }
}
