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

/// What Ray typed, understood: a cfx.re join code or a direct address.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ServerRef {
    Code(String),
    /// "host:port" (an IP or a domain).
    Address(String),
}

impl ServerRef {
    /// How it's saved in settings: the code, or "host:port".
    pub fn stored(&self) -> String {
        match self {
            ServerRef::Code(c) | ServerRef::Address(c) => c.clone(),
        }
    }
    pub fn from_stored(s: &str) -> Option<ServerRef> {
        parse_input(s)
    }
    /// What FiveM opens to join.
    pub fn connect_url(&self) -> String {
        match self {
            ServerRef::Code(c) => format!("fivem://connect/cfx.re/join/{c}"),
            ServerRef::Address(a) => format!("fivem://connect/{a}"),
        }
    }
}

fn is_code(s: &str) -> bool {
    (4..=12).contains(&s.len()) && s.chars().all(|c| c.is_ascii_alphanumeric())
}

fn is_host(s: &str) -> bool {
    !s.is_empty() && s.len() <= 253 && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-') && !s.starts_with('.') && !s.starts_with('-')
}

/// Understands every way a FiveM server gets shared:
/// cfx.re/join/abc123, https://cfx.re/join/abc123, "connect cfx.re/join/abc123",
/// fivem://connect/..., servers.fivem.net/servers/detail/abc123, abc123,
/// 1.2.3.4:30120, play.server.com:30120, or just an IP / domain (port 30120).
pub fn parse_input(input: &str) -> Option<ServerRef> {
    let mut t = input.trim().trim_matches(|c| c == '"' || c == '\'' || c == '<' || c == '>').trim().to_string();
    for prefix in ["connect ", "fivem://connect/", "https://", "http://", "www."] {
        if t.to_ascii_lowercase().starts_with(prefix) {
            t = t[prefix.len()..].trim().to_string();
        }
    }
    let lower = t.to_ascii_lowercase();
    for marker in ["cfx.re/join/", "servers.fivem.net/servers/detail/", "/servers/detail/", "/join/"] {
        if let Some(i) = lower.find(marker) {
            let code: String = t[i + marker.len()..].chars().take_while(|c| c.is_ascii_alphanumeric()).collect();
            return is_code(&code).then(|| ServerRef::Code(code.to_ascii_lowercase()));
        }
    }
    let t = t.trim_end_matches('/');
    if let Some((host, port)) = t.rsplit_once(':') {
        let port_ok = port.parse::<u16>().is_ok_and(|p| p > 0);
        return (port_ok && is_host(host)).then(|| ServerRef::Address(format!("{}:{port}", host.to_ascii_lowercase())));
    }
    if t.contains('.') && is_host(t) {
        return Some(ServerRef::Address(format!("{}:30120", t.to_ascii_lowercase())));
    }
    is_code(t).then(|| ServerRef::Code(t.to_ascii_lowercase()))
}

/// Kept for older callers: the join code, if the input is one.
pub fn join_code(input: &str) -> Option<String> {
    match parse_input(input)? {
        ServerRef::Code(c) => Some(c),
        ServerRef::Address(_) => None,
    }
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

fn offline(code: &str, name: &str, now: i64) -> ServerStatus {
    ServerStatus {
        code: code.into(),
        online: false,
        name: name.into(),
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
    }
}

/// FiveM's server list moved to frontend.cfx-services.net; the old address is the fallback.
const LIST_URLS: &[&str] = &["https://frontend.cfx-services.net/api/servers/single/", "https://servers-frontend.fivem.net/api/servers/single/"];
const BROWSER_UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0 Safari/537.36";

enum ListAnswer {
    Found(String),
    NotListed,
    Unreachable(String),
}

fn ask_list(agent: &ureq::Agent, code: &str) -> ListAnswer {
    let mut last = String::new();
    let mut not_listed = false;
    for base in LIST_URLS {
        match agent.get(format!("{base}{code}")).header("User-Agent", BROWSER_UA).header("Accept", "application/json").call() {
            Ok(mut r) => match r.status().as_u16() {
                200 => match r.body_mut().read_to_string() {
                    Ok(body) if body.trim_start().starts_with('{') => return ListAnswer::Found(body),
                    _ => last = "The server list sent something unexpected.".into(),
                },
                404 => not_listed = true,
                code => last = format!("The server list answered {code}."),
            },
            Err(e) => last = e.to_string(),
        }
    }
    if not_listed { ListAnswer::NotListed } else { ListAnswer::Unreachable(last) }
}

/// cfx.re/join/<code> tells FiveM where the server really is (X-CitizenFX-Url).
pub fn resolve_join(code: &str) -> Option<String> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(6)))
        .max_redirects(0)
        .http_status_as_error(false)
        .user_agent("CitizenFX/1")
        .build()
        .into();
    let r = agent.get(format!("https://cfx.re/join/{code}")).call().ok()?;
    let url = r.headers().get("x-citizenfx-url")?.to_str().ok()?.to_string();
    endpoint_from_url(&url)
}

/// "http://1.2.3.4:30120/" -> "1.2.3.4:30120"
pub fn endpoint_from_url(url: &str) -> Option<String> {
    let rest = url.trim().trim_start_matches("https://").trim_start_matches("http://");
    let host = rest.split('/').next()?.to_string();
    match parse_input(&host)? {
        ServerRef::Address(a) => Some(a),
        ServerRef::Code(_) => None,
    }
}

#[derive(Deserialize, Default)]
struct Dynamic {
    #[serde(default)]
    hostname: String,
    #[serde(default)]
    clients: u32,
    #[serde(default, rename = "sv_maxclients", deserialize_with = "num_or_string")]
    max: u32,
}

fn num_or_string<'de, D: serde::Deserializer<'de>>(d: D) -> std::result::Result<u32, D::Error> {
    let v = serde_json::Value::deserialize(d)?;
    Ok(match v {
        serde_json::Value::Number(n) => n.as_u64().unwrap_or(0) as u32,
        serde_json::Value::String(s) => s.trim().parse().unwrap_or(0),
        _ => 0,
    })
}

#[derive(Deserialize, Default)]
struct Info {
    #[serde(default)]
    vars: std::collections::HashMap<String, serde_json::Value>,
    #[serde(default)]
    resources: Vec<serde_json::Value>,
}

/// Status straight from the server (dynamic.json + info.json + players.json).
pub fn parse_direct(address: &str, dynamic: Option<&str>, info: Option<&str>, players: Option<&str>, now: i64) -> Option<ServerStatus> {
    let d: Option<Dynamic> = dynamic.and_then(|t| serde_json::from_str(t).ok());
    let i: Option<Info> = info.and_then(|t| serde_json::from_str(t).ok());
    if d.is_none() && i.is_none() {
        return None;
    }
    let d = d.unwrap_or_default();
    let i = i.unwrap_or_default();
    let var = |k: &str| i.vars.get(k).map(|v| v.as_str().map(String::from).unwrap_or_else(|| v.to_string()));
    let pure_level = var("sv_pureLevel").and_then(|v| v.trim_matches('"').parse().ok()).unwrap_or(0);
    let name = var("sv_projectName").map(|n| strip_colours(&n)).filter(|n| !n.is_empty()).or_else(|| Some(strip_colours(&d.hostname)).filter(|n| !n.is_empty())).or_else(|| var("sv_hostname").map(|n| strip_colours(&n))).unwrap_or_else(|| address.to_string());
    let list: Option<Vec<ApiPlayer>> = players.and_then(|t| serde_json::from_str(t).ok());
    let max = if d.max > 0 { d.max } else { var("sv_maxClients").and_then(|v| v.trim_matches('"').parse().ok()).unwrap_or(0) };
    Some(ServerStatus {
        code: address.to_string(),
        online: true,
        name,
        description: var("sv_projectDesc").map(|n| strip_colours(&n)).unwrap_or_default(),
        players: list.as_ref().map(|l| l.len() as u32).filter(|_| d.clients == 0).unwrap_or(d.clients),
        max_players: max,
        game_build: var("sv_enforceGameBuild"),
        pure_level,
        pure_note: pure_note(pure_level),
        endpoint: Some(address.to_string()),
        ping_ms: None,
        player_list: list.map(|l| l.into_iter().map(|p| Player { name: strip_colours(&p.name), id: p.id, ping: p.ping }).collect()),
        resources: i.resources.len(),
        checked_at: now,
    })
}

fn get_text(agent: &ureq::Agent, url: &str) -> Option<String> {
    let mut r = agent.get(url).call().ok()?;
    if r.status().as_u16() != 200 {
        return None;
    }
    r.body_mut().read_to_string().ok()
}

/// Asks the server itself. None = it didn't answer (offline or restarting).
pub fn fetch_direct(address: &str, now: i64) -> Option<ServerStatus> {
    let agent = crate::net::agent(5);
    let base = format!("http://{address}");
    let dynamic = get_text(&agent, &format!("{base}/dynamic.json"));
    let info = get_text(&agent, &format!("{base}/info.json"));
    let players = get_text(&agent, &format!("{base}/players.json"));
    parse_direct(address, dynamic.as_deref(), info.as_deref(), players.as_deref(), now)
}

/// Live status for a saved server. `known_name` is shown while it's offline.
pub fn fetch(server: &ServerRef, known_name: Option<&str>) -> Result<ServerStatus> {
    let now = crate::now_secs();
    let mut status = match server {
        ServerRef::Address(address) => match fetch_direct(address, now) {
            Some(s) => s,
            None => {
                // Unreachable: offline if it can't even be connected to, otherwise it blocks queries.
                let reachable = crate::net::ping::tcp_ping(address, Duration::from_secs(3)).is_some();
                let mut s = offline(address, known_name.unwrap_or(address), now);
                if reachable {
                    s.online = true;
                    s.endpoint = Some(address.clone());
                    s.description = "This server doesn't share its details, but it's answering.".into();
                }
                s
            }
        },
        ServerRef::Code(code) => {
            let agent = crate::net::agent(8);
            match ask_list(&agent, code) {
                ListAnswer::Found(body) => {
                    let mut s = parse_api(code, &body, now)?;
                    if s.player_list.is_none() {
                        if let Some(endpoint) = s.endpoint.clone() {
                            s.player_list = fetch_direct(&endpoint, now).and_then(|d| d.player_list);
                        }
                    }
                    s
                }
                answer => {
                    // Not in the list (private, or restarting) or the list is down: ask cfx.re where it is.
                    match resolve_join(code).and_then(|endpoint| fetch_direct(&endpoint, now)) {
                        Some(mut s) => {
                            s.code = code.clone();
                            s
                        }
                        None => match answer {
                            ListAnswer::Unreachable(why) if known_name.is_none() => {
                                return Err(HubError::msg(format!("Couldn't reach FiveM's server list ({why}). Check your internet, or paste the server's IP:port instead.")));
                            }
                            _ => offline(code, known_name.unwrap_or(code), now),
                        },
                    }
                }
            }
        }
    };
    if let Some(endpoint) = status.endpoint.clone() {
        status.ping_ms = crate::net::ping::tcp_ping(&endpoint, Duration::from_secs(2));
    }
    Ok(status)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn understands_every_way_a_server_is_shared() {
        let code = |s: &str| ServerRef::Code(s.into());
        let addr = |s: &str| ServerRef::Address(s.into());
        assert_eq!(parse_input("https://cfx.re/join/AbC123"), Some(code("abc123")));
        assert_eq!(parse_input("cfx.re/join/x9y8z7/"), Some(code("x9y8z7")));
        assert_eq!(parse_input("  connect cfx.re/join/qz5brj  "), Some(code("qz5brj")));
        assert_eq!(parse_input("fivem://connect/cfx.re/join/qz5brj"), Some(code("qz5brj")));
        assert_eq!(parse_input("https://servers.fivem.net/servers/detail/qz5brj"), Some(code("qz5brj")));
        assert_eq!(parse_input("https://cfx.re/join/qz5brj?ref=discord"), Some(code("qz5brj")));
        assert_eq!(parse_input("qz5brj"), Some(code("qz5brj")));
        assert_eq!(parse_input("203.0.113.9:30120"), Some(addr("203.0.113.9:30120")));
        assert_eq!(parse_input("connect 203.0.113.9:30120"), Some(addr("203.0.113.9:30120")));
        assert_eq!(parse_input("fivem://connect/Play.MyServer.com:30125"), Some(addr("play.myserver.com:30125")));
        assert_eq!(parse_input("play.myserver.com"), Some(addr("play.myserver.com:30120")));
        assert_eq!(parse_input("abc"), None);
        assert_eq!(parse_input("bad code!"), None);
        assert_eq!(parse_input("1.2.3.4:99999"), None);
        assert_eq!(parse_input("cfx.re/join/"), None);
        assert_eq!(code("abc123").connect_url(), "fivem://connect/cfx.re/join/abc123");
        assert_eq!(addr("1.2.3.4:30120").connect_url(), "fivem://connect/1.2.3.4:30120");
        assert_eq!(endpoint_from_url("http://203.0.113.9:30120/"), Some("203.0.113.9:30120".into()));
    }

    #[test]
    fn reads_a_server_directly() {
        let dynamic = r#"{"clients":42,"gametype":"Roleplay","hostname":"^2Sunset ^7City | Fresh Eco","mapname":"Los Santos","sv_maxclients":"128"}"#;
        let info = r#"{"vars":{"sv_projectName":"Sunset City RP","sv_projectDesc":"Chill RP","sv_enforceGameBuild":"3258","sv_pureLevel":"2"},"resources":["a","b","c"]}"#;
        let players = r#"[{"name":"Kez","id":3,"ping":40}]"#;
        let s = parse_direct("1.2.3.4:30120", Some(dynamic), Some(info), Some(players), 9).unwrap();
        assert_eq!(s.name, "Sunset City RP", "the real server name, never a default");
        assert_eq!((s.players, s.max_players), (42, 128));
        assert_eq!(s.pure_level, 2);
        assert_eq!(s.player_list.unwrap()[0].name, "Kez");
        let only_dynamic = parse_direct("1.2.3.4:30120", Some(dynamic), None, None, 9).unwrap();
        assert_eq!(only_dynamic.name, "Sunset City | Fresh Eco");
        assert!(only_dynamic.player_list.is_none());
        assert!(parse_direct("x:1", None, Some("<html>"), None, 0).is_none());
    }

    #[test]
    fn parses_server_list_answer() {
        let json = r#"{"EndPoint":"abc123","Data":{"clients":212,"sv_maxclients":400,"hostname":"^1Harbour ^7City  | Serious RP","resources":["a","b"],"vars":{"sv_enforceGameBuild":"3095","sv_pureLevel":"1","sv_projectName":"^4Harbour City RP","sv_projectDesc":"Aussie RP"},"players":[{"name":"^2Ray","id":7,"ping":31}],"connectEndPoints":["https://cfx-proxy.example","203.0.113.9:30120"]}}"#;
        let s = parse_api("abc123", json, 5).unwrap();
        assert_eq!(s.name, "Harbour City RP");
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
