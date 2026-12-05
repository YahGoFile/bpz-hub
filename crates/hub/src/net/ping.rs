//! Ping without admin: time to open a TCP connection (what a game's first
//! handshake costs). Works for FiveM servers (port 30120) and web hosts (443).

use serde::{Deserialize, Serialize};
use std::net::{TcpStream, ToSocketAddrs};
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Target {
    pub name: String,
    /// "host:port"
    pub address: String,
}

/// Milliseconds, or None if it didn't answer within the timeout.
pub fn tcp_ping(address: &str, timeout: Duration) -> Option<f64> {
    let addr = address.to_socket_addrs().ok()?.next()?;
    let start = Instant::now();
    TcpStream::connect_timeout(&addr, timeout).ok()?;
    Some(start.elapsed().as_secs_f64() * 1000.0)
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PingStats {
    pub avg: Option<f64>,
    pub min: Option<f64>,
    pub jitter: Option<f64>,
    pub loss: f64,
}

/// Average, best, jitter (mean change between tries) and loss share.
pub fn stats(samples: &[Option<f64>]) -> PingStats {
    let ok: Vec<f64> = samples.iter().flatten().copied().collect();
    let loss = if samples.is_empty() { 0.0 } else { 1.0 - ok.len() as f64 / samples.len() as f64 };
    if ok.is_empty() {
        return PingStats { avg: None, min: None, jitter: None, loss };
    }
    let avg = ok.iter().sum::<f64>() / ok.len() as f64;
    let min = ok.iter().copied().fold(f64::MAX, f64::min);
    let jitter = (ok.len() > 1).then(|| ok.windows(2).map(|w| (w[1] - w[0]).abs()).sum::<f64>() / (ok.len() - 1) as f64);
    PingStats { avg: Some(avg), min: Some(min), jitter, loss }
}

/// A ping spike worth a toast: well above the recent normal, or lost.
pub fn is_spike(recent: &[f64], latest: Option<f64>) -> bool {
    let Some(latest) = latest else { return recent.len() >= 3 };
    if recent.len() < 5 {
        return false;
    }
    let mut sorted = recent.to_vec();
    sorted.sort_by(f64::total_cmp);
    let median = sorted[sorted.len() / 2];
    latest > median * 1.6 + 25.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stats_and_spikes() {
        let s = stats(&[Some(20.0), Some(30.0), None, Some(25.0)]);
        assert_eq!(s.avg, Some(25.0));
        assert_eq!(s.min, Some(20.0));
        assert_eq!(s.jitter, Some(7.5));
        assert_eq!(s.loss, 0.25);
        assert_eq!(stats(&[None]).avg, None);
        let normal = [30.0, 31.0, 29.0, 33.0, 30.0];
        assert!(!is_spike(&normal, Some(40.0)));
        assert!(is_spike(&normal, Some(120.0)));
        assert!(is_spike(&normal, None));
    }

    #[test]
    fn local_ping_works() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap().to_string();
        assert!(tcp_ping(&addr, Duration::from_secs(1)).is_some());
        assert!(tcp_ping("not a host", Duration::from_millis(200)).is_none());
    }
}
