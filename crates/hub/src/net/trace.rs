//! Lag finder: where the milliseconds come from on the way to a server, using
//! Windows' `tracert` (no admin needed).

use serde::Serialize;
use std::net::Ipv4Addr;

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Hop {
    pub n: u32,
    pub address: Option<String>,
    pub times: Vec<Option<f64>>,
    pub avg: Option<f64>,
    /// "router", "isp", "internet", "server", "hidden"
    pub zone: String,
}

pub fn parse_hop(line: &str) -> Option<Hop> {
    let mut words = line.split_whitespace().peekable();
    let n: u32 = words.next()?.parse().ok()?;
    let mut times = Vec::new();
    while times.len() < 3 {
        match words.next()? {
            "*" => times.push(None),
            w => {
                let ms = w.trim_start_matches('<').parse::<f64>().ok()?;
                let ms = if w.starts_with('<') { ms / 2.0 } else { ms };
                if words.peek() == Some(&"ms") {
                    words.next();
                }
                times.push(Some(ms));
            }
        }
    }
    let rest: Vec<&str> = words.collect();
    let address = rest.last().filter(|w| w.parse::<std::net::IpAddr>().is_ok() || w.trim_matches(|c| c == '[' || c == ']').parse::<std::net::IpAddr>().is_ok()).map(|w| w.trim_matches(|c| c == '[' || c == ']').to_string());
    let ok: Vec<f64> = times.iter().flatten().copied().collect();
    let avg = (!ok.is_empty()).then(|| ok.iter().sum::<f64>() / ok.len() as f64);
    Some(Hop { n, address, times, avg, zone: String::new() })
}

fn is_private(ip: &str) -> bool {
    match ip.parse::<Ipv4Addr>() {
        Ok(ip) => {
            let o = ip.octets();
            ip.is_private() || ip.is_loopback() || (o[0] == 100 && (64..128).contains(&o[1]))
        }
        Err(_) => false,
    }
}

/// Labels each hop: your router, your ISP, the internet, the server.
pub fn label(hops: &mut [Hop], target_ip: Option<&str>) {
    let mut seen_public = 0;
    let last = hops.len();
    for (i, hop) in hops.iter_mut().enumerate() {
        hop.zone = match hop.address.as_deref() {
            None => "hidden".into(),
            Some(a) if Some(a) == target_ip || i + 1 == last => "server".into(),
            Some(a) if i == 0 && is_private(a) => "router".into(),
            Some(a) if is_private(a) => "isp".into(),
            Some(_) => {
                seen_public += 1;
                if seen_public <= 2 { "isp".into() } else { "internet".into() }
            }
        };
    }
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Breakdown {
    pub home_ms: f64,
    pub isp_ms: f64,
    pub internet_ms: f64,
    pub total_ms: f64,
    pub verdict: String,
}

/// Splits the total into home, ISP and the rest, with a plain verdict.
pub fn breakdown(hops: &[Hop]) -> Option<Breakdown> {
    let total = hops.iter().rev().find_map(|h| h.avg)?;
    let home = hops.iter().find(|h| h.zone == "router").and_then(|h| h.avg).unwrap_or(0.0);
    let isp_end = hops.iter().filter(|h| h.zone == "isp").filter_map(|h| h.avg).fold(home, f64::max);
    let isp = (isp_end - home).max(0.0);
    let internet = (total - isp_end).max(0.0);
    let verdict = if home >= 8.0 {
        format!("Your home network adds {home:.0} ms before anything leaves the house. That's usually Wi-Fi; a cable would bring it near 1 ms.")
    } else if isp >= 25.0 {
        format!("Your internet provider adds {isp:.0} ms. If it's always like this, it's worth a call to them or trying at a different time.")
    } else if total >= 120.0 {
        format!("Most of the {total:.0} ms is distance to the server. Nothing to fix at home; a closer server would help.")
    } else {
        format!("Your connection looks healthy: home {home:.0} ms, provider {isp:.0} ms, the rest is distance. Nothing to fix at home.")
    };
    Some(Breakdown { home_ms: home, isp_ms: isp, internet_ms: internet, total_ms: total, verdict })
}

#[cfg(test)]
mod tests {
    use super::*;

    const OUT: &str = "\nTracing route to 203.0.113.9 over a maximum of 20 hops\n\n  1    <1 ms    <1 ms    <1 ms  192.168.1.1\n  2     9 ms     8 ms    10 ms  100.64.0.1\n  3    11 ms     *       12 ms  198.51.100.1\n  4     *        *        *     Request timed out.\n  5    14 ms    13 ms    14 ms  198.51.100.77\n  6    40 ms    41 ms    39 ms  203.0.113.9\n\nTrace complete.\n";

    #[test]
    fn parses_and_explains_a_route() {
        let mut hops: Vec<Hop> = OUT.lines().filter_map(parse_hop).collect();
        assert_eq!(hops.len(), 6);
        assert_eq!(hops[0].avg, Some(0.5));
        assert_eq!(hops[2].times, vec![Some(11.0), None, Some(12.0)]);
        assert_eq!(hops[3].address, None);
        label(&mut hops, Some("203.0.113.9"));
        let zones: Vec<&str> = hops.iter().map(|h| h.zone.as_str()).collect();
        assert_eq!(zones, ["router", "isp", "isp", "hidden", "isp", "server"]);
        let b = breakdown(&hops).unwrap();
        assert_eq!(b.total_ms, 40.0);
        assert!(b.verdict.contains("healthy"));
    }

    #[test]
    fn blames_wifi_when_the_router_is_slow() {
        let mut hops: Vec<Hop> = ["  1    15 ms    20 ms    18 ms  192.168.0.1", "  2    30 ms    31 ms    29 ms  1.2.3.4"].iter().filter_map(|l| parse_hop(l)).collect();
        label(&mut hops, None);
        assert!(breakdown(&hops).unwrap().verdict.contains("home network"));
        assert!(parse_hop("Tracing route to x").is_none());
    }
}
