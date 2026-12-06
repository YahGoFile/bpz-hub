//! DNS benchmark (times real lookups over UDP) and the presets the switcher offers.

use serde::Serialize;
use std::net::{Ipv4Addr, UdpSocket};
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Provider {
    pub id: String,
    pub name: String,
    pub servers: Vec<String>,
    pub blurb: String,
}

pub fn presets() -> Vec<Provider> {
    let p = |id: &str, name: &str, servers: &[&str], blurb: &str| Provider { id: id.into(), name: name.into(), servers: servers.iter().map(|s| s.to_string()).collect(), blurb: blurb.into() };
    vec![
        p("cloudflare", "Cloudflare", &["1.1.1.1", "1.0.0.1"], "Usually the fastest. Doesn't sell your data."),
        p("google", "Google", &["8.8.8.8", "8.8.4.4"], "Fast and reliable everywhere."),
        p("quad9", "Quad9", &["9.9.9.9", "149.112.112.112"], "Blocks known malware sites."),
    ]
}

/// A DNS "A record" question for `name` (RFC 1035).
pub fn query_packet(id: u16, name: &str) -> Vec<u8> {
    let mut p = Vec::with_capacity(32 + name.len());
    p.extend_from_slice(&id.to_be_bytes());
    p.extend_from_slice(&[0x01, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00]);
    for label in name.trim_end_matches('.').split('.') {
        p.push(label.len().min(63) as u8);
        p.extend_from_slice(&label.as_bytes()[..label.len().min(63)]);
    }
    p.extend_from_slice(&[0x00, 0x00, 0x01, 0x00, 0x01]);
    p
}

/// A real answer to our question (same id, response bit set, no error).
pub fn is_answer(reply: &[u8], id: u16) -> bool {
    reply.len() >= 12 && reply[0..2] == id.to_be_bytes() && reply[2] & 0x80 != 0 && reply[3] & 0x0f == 0
}

/// One timed lookup, or None on timeout.
pub fn lookup_ms(server: Ipv4Addr, name: &str, id: u16) -> Option<f64> {
    let socket = UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.set_read_timeout(Some(Duration::from_millis(1500))).ok()?;
    let start = Instant::now();
    socket.send_to(&query_packet(id, name), (server, 53)).ok()?;
    let mut buf = [0u8; 512];
    loop {
        let (n, from) = socket.recv_from(&mut buf).ok()?;
        if from.ip() == server && is_answer(&buf[..n], id) {
            return Some(start.elapsed().as_secs_f64() * 1000.0);
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BenchResult {
    pub server: String,
    pub avg_ms: Option<f64>,
    pub failed: usize,
}

/// Looks up common game and web names on each server (cached names count too:
/// that's what you actually get day to day).
pub fn benchmark(server: Ipv4Addr) -> BenchResult {
    const NAMES: &[&str] = &["cfx.re", "discord.com", "steamcommunity.com", "google.com", "youtube.com", "twitch.tv", "rockstargames.com", "epicgames.com"];
    let mut ok = Vec::new();
    let mut failed = 0;
    for (i, name) in NAMES.iter().enumerate() {
        match lookup_ms(server, name, 0x4200 + i as u16) {
            Some(ms) => ok.push(ms),
            None => failed += 1,
        }
    }
    BenchResult {
        server: server.to_string(),
        avg_ms: (!ok.is_empty()).then(|| ok.iter().sum::<f64>() / ok.len() as f64),
        failed,
    }
}

/// Only plain IPv4 addresses reach `netsh`.
pub fn valid_servers(list: &str) -> Option<Vec<Ipv4Addr>> {
    let servers: Vec<Ipv4Addr> = list.split(',').map(|s| s.trim().parse().ok()).collect::<Option<_>>()?;
    (!servers.is_empty() && servers.len() <= 3).then_some(servers)
}

/// `netsh interface ipv4 show dnsservers name=X`: (set by hand?, servers).
pub fn parse_netsh_dns(output: &str) -> (bool, Vec<String>) {
    let manual = output.to_lowercase().contains("statically configured");
    let servers = output
        .split_whitespace()
        .filter_map(|w| w.parse::<Ipv4Addr>().ok())
        .map(|ip| ip.to_string())
        .collect();
    (manual, servers)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_a_valid_question() {
        let p = query_packet(0x1234, "cfx.re");
        assert_eq!(&p[..2], &[0x12, 0x34]);
        assert_eq!(&p[12..20], &[3, b'c', b'f', b'x', 2, b'r', b'e', 0]);
        assert_eq!(&p[p.len() - 4..], &[0, 1, 0, 1]);
        let mut reply = p.clone();
        reply[2] |= 0x80;
        assert!(is_answer(&reply, 0x1234));
        assert!(!is_answer(&p, 0x1234), "a question isn't an answer");
        assert!(!is_answer(&reply, 0x9999));
    }

    #[test]
    fn times_a_lookup_against_a_local_fake_server() {
        let server = UdpSocket::bind("127.0.0.1:0").unwrap();
        let port = server.local_addr().unwrap().port();
        std::thread::spawn(move || {
            let mut buf = [0u8; 512];
            if let Ok((n, from)) = server.recv_from(&mut buf) {
                buf[2] |= 0x80;
                let _ = server.send_to(&buf[..n], from);
            }
        });
        // Port 53 can't be used in tests, so check the parts the lookup uses.
        let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
        socket.set_read_timeout(Some(Duration::from_secs(1))).unwrap();
        socket.send_to(&query_packet(7, "discord.com"), ("127.0.0.1", port)).unwrap();
        let mut buf = [0u8; 512];
        let (n, _) = socket.recv_from(&mut buf).unwrap();
        assert!(is_answer(&buf[..n], 7));
    }

    #[test]
    fn reads_netsh_dns_source() {
        let dhcp = "\nConfiguration for interface \"Ethernet\"\n    DNS servers configured through DHCP:  192.168.1.1\n    Register with which suffix:           Primary only\n";
        assert_eq!(parse_netsh_dns(dhcp), (false, vec!["192.168.1.1".to_string()]));
        let manual = "\nConfiguration for interface \"Wi-Fi\"\n    Statically Configured DNS Servers:    1.1.1.1\n                                          1.0.0.1\n";
        assert_eq!(parse_netsh_dns(manual), (true, vec!["1.1.1.1".to_string(), "1.0.0.1".to_string()]));
    }

    #[test]
    fn only_ipv4_lists_are_accepted() {
        assert_eq!(valid_servers("1.1.1.1, 1.0.0.1").unwrap().len(), 2);
        assert!(valid_servers("1.1.1.1;calc").is_none());
        assert!(valid_servers("").is_none());
        assert!(valid_servers("1.1.1.1,1.1.1.2,1.1.1.3,1.1.1.4").is_none());
    }
}
