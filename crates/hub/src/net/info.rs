//! Connection details from `ipconfig /all` and `netsh wlan show interfaces`.

use crate::cmd;
use serde::Serialize;

#[derive(Debug, Clone, Default, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Adapter {
    pub name: String,
    pub description: String,
    pub kind: String,
    pub mac: String,
    pub ipv4: Vec<String>,
    pub ipv6: Vec<String>,
    pub gateway: Vec<String>,
    pub dns: Vec<String>,
    pub dhcp: bool,
    pub connected: bool,
}

#[derive(Debug, Clone, Default, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Wifi {
    pub ssid: String,
    pub radio: String,
    pub band: String,
    pub channel: String,
    pub signal: Option<u32>,
    pub rx_mbps: Option<f64>,
    pub tx_mbps: Option<f64>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Connection {
    pub adapters: Vec<Adapter>,
    /// The adapter with a default gateway (what games actually use).
    pub active: Option<Adapter>,
    pub wifi: Option<Wifi>,
    pub tip: Option<String>,
}

/// Every adapter, with multi-line values (DNS, gateway) kept together.
pub fn parse_ipconfig(output: &str) -> Vec<Adapter> {
    let mut adapters: Vec<Adapter> = Vec::new();
    let mut last_key = String::new();
    for line in output.lines() {
        if line.trim().is_empty() {
            continue;
        }
        if !line.starts_with(' ') && line.trim_end().ends_with(':') {
            let header = line.trim_end().trim_end_matches(':');
            if let Some(i) = header.find(" adapter ") {
                adapters.push(Adapter { kind: header[..i].to_string(), name: header[i + 9..].to_string(), connected: true, ..Default::default() });
            }
            last_key.clear();
            continue;
        }
        let Some(adapter) = adapters.last_mut() else { continue };
        let (key, value) = match line.find(" : ") {
            Some(i) if line[..i].contains(". ") || line[..i].trim_end().ends_with('.') || !line[..i].trim().is_empty() => {
                let key = line[..i].trim().trim_end_matches(['.', ' ']).to_string();
                (key, line[i + 3..].trim().to_string())
            }
            _ => (last_key.clone(), line.trim().to_string()),
        };
        let clean = value.split('(').next().unwrap_or("").trim().to_string();
        match key.as_str() {
            "Description" => adapter.description = value,
            "Physical Address" => adapter.mac = value,
            "DHCP Enabled" => adapter.dhcp = value.eq_ignore_ascii_case("yes"),
            "Media State" => adapter.connected = !value.to_lowercase().contains("disconnected"),
            "IPv4 Address" | "Autoconfiguration IPv4 Address" => adapter.ipv4.push(clean),
            "IPv6 Address" | "Temporary IPv6 Address" | "Link-local IPv6 Address" => adapter.ipv6.push(clean),
            "Default Gateway" if !clean.is_empty() => adapter.gateway.push(clean),
            "DNS Servers" if !clean.is_empty() => adapter.dns.push(clean),
            _ => {}
        }
        last_key = key;
    }
    adapters
}

pub fn parse_wlan(output: &str) -> Option<Wifi> {
    let mut wifi = Wifi::default();
    let mut connected = false;
    for line in output.lines() {
        let Some((k, v)) = line.split_once(" : ") else { continue };
        let (k, v) = (k.trim(), v.trim());
        match k {
            "State" => connected = v.eq_ignore_ascii_case("connected"),
            "SSID" => wifi.ssid = v.into(),
            "Radio type" => wifi.radio = v.into(),
            "Band" => wifi.band = v.into(),
            "Channel" => wifi.channel = v.into(),
            "Signal" => wifi.signal = v.trim_end_matches('%').parse().ok(),
            "Receive rate (Mbps)" => wifi.rx_mbps = v.parse().ok(),
            "Transmit rate (Mbps)" => wifi.tx_mbps = v.parse().ok(),
            _ => {}
        }
    }
    connected.then_some(wifi)
}

/// The Wi-Fi vs cable tip, in plain words.
pub fn tip(active: Option<&Adapter>, wifi: Option<&Wifi>) -> Option<String> {
    let active = active?;
    let on_wifi = active.kind.to_lowercase().contains("wireless") || active.description.to_lowercase().contains("wi-fi");
    if !on_wifi {
        return None;
    }
    let wifi = wifi?;
    let channel: u32 = wifi.channel.parse().unwrap_or(0);
    let on_24 = wifi.band.starts_with("2.4") || (wifi.band.is_empty() && (1..=14).contains(&channel));
    if on_24 {
        Some("You're on 2.4 GHz Wi-Fi, which is slower and busier. Switching to 5 GHz or plugging in a cable will cut your ping.".into())
    } else if wifi.signal.is_some_and(|s| s < 60) {
        Some(format!("Your Wi-Fi signal is {}%. Moving closer to the router or using a cable will make ping steadier.", wifi.signal.unwrap_or(0)))
    } else {
        Some("You're on Wi-Fi. A cable gives the steadiest ping for FiveM.".into())
    }
}

pub fn read() -> Connection {
    let adapters = cmd::run("ipconfig", &["/all"]).map(|o| parse_ipconfig(&o)).unwrap_or_default();
    let wifi = cmd::run_lenient("netsh", &["wlan", "show", "interfaces"]).ok().and_then(|o| parse_wlan(&o));
    let active = adapters.iter().find(|a| a.connected && a.gateway.iter().any(|g| g.contains('.'))).cloned();
    let tip = tip(active.as_ref(), wifi.as_ref());
    Connection { adapters: adapters.into_iter().filter(|a| a.connected).collect(), active, wifi, tip }
}

#[cfg(test)]
mod tests {
    use super::*;

    const IPCONFIG: &str = "\nWindows IP Configuration\n\n   Host Name . . . . . . . . . . . . : PC\n\nEthernet adapter Ethernet:\n\n   Connection-specific DNS Suffix  . : \n   Description . . . . . . . . . . . : Realtek PCIe 2.5GbE Family Controller\n   Physical Address. . . . . . . . . : 00-11-22-33-44-55\n   DHCP Enabled. . . . . . . . . . . : Yes\n   IPv4 Address. . . . . . . . . . . : 192.168.1.50(Preferred) \n   Subnet Mask . . . . . . . . . . . : 255.255.255.0\n   Default Gateway . . . . . . . . . : fe80::1%12\n                                       192.168.1.1\n   DNS Servers . . . . . . . . . . . : 192.168.1.1\n                                       1.1.1.1\n\nWireless LAN adapter Wi-Fi:\n\n   Media State . . . . . . . . . . . : Media disconnected\n   Description . . . . . . . . . . . : Intel(R) Wi-Fi 6 AX201\n";

    #[test]
    fn parses_ipconfig_multiline_dns_and_gateway() {
        let a = parse_ipconfig(IPCONFIG);
        assert_eq!(a.len(), 2);
        assert_eq!(a[0].name, "Ethernet");
        assert_eq!(a[0].ipv4, vec!["192.168.1.50"]);
        assert_eq!(a[0].gateway, vec!["fe80::1%12", "192.168.1.1"]);
        assert_eq!(a[0].dns, vec!["192.168.1.1", "1.1.1.1"], "every DNS server, not just the first");
        assert!(a[0].dhcp && a[0].connected);
        assert!(!a[1].connected);
        assert_eq!(a[1].kind, "Wireless LAN");
    }

    #[test]
    fn wifi_and_tips() {
        let out = "\n    Name                   : Wi-Fi\n    State                  : connected\n    SSID                   : Home\n    Radio type             : 802.11n\n    Band                   : 2.4 GHz\n    Channel                : 6\n    Receive rate (Mbps)    : 144.4\n    Signal                 : 81%\n";
        let w = parse_wlan(out).unwrap();
        assert_eq!(w.signal, Some(81));
        assert_eq!(w.rx_mbps, Some(144.4));
        let wifi_adapter = Adapter { kind: "Wireless LAN".into(), ..Default::default() };
        assert!(tip(Some(&wifi_adapter), Some(&w)).unwrap().contains("2.4 GHz"));
        let cable = Adapter { kind: "Ethernet".into(), ..Default::default() };
        assert!(tip(Some(&cable), Some(&w)).is_none());
        assert!(parse_wlan("    State : disconnected").is_none());
    }
}
