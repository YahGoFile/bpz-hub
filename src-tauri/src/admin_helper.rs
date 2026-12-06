//! Admin only when needed (see Standards): Wain Hub itself never runs as
//! admin. For clean-ups that need it (Windows temp, Windows Update files) it
//! starts a second copy of itself as admin with
//! `--bpz-admin-clean <request.json> <report.json>`, which runs only the
//! named *built-in* rules and exits. The request can't name paths, so even a
//! tampered request file can only run Wain Hub's own rules.

use bpz_storage::rules::{clean, CleanRequest, RuleSet, SystemEnv};
use bpz_storage::safety::Safety;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::time::SystemTime;

pub const FLAG: &str = "--bpz-admin-clean";

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AdminRequest {
    pub rule_ids: Vec<String>,
    pub restore_bin: PathBuf,
    pub label: String,
}

/// Turns an "All users" startup app on/off: `--bpz-admin-startup <id> <1|0>`.
/// Only ever writes Windows' StartupApproved flag for that one entry.
pub const STARTUP_FLAG: &str = "--bpz-admin-startup";
/// Writes Wain Hub's mic preset into Equalizer APO: `--bpz-admin-apo <mic-name-file> <1|0>`.
/// The content is Wain Hub's built-in preset; only the mic name comes from the file.
pub const APO_FLAG: &str = "--bpz-admin-apo";

/// Sets one built-in tweak's own registry values: `--bpz-admin-tweak <id> <values.json>`.
pub const TWEAK_FLAG: &str = "--bpz-admin-tweak";
/// Sets DNS servers on one connected adapter: `--bpz-admin-dns <adapter> <auto|ip,ip>`.
pub const DNS_FLAG: &str = "--bpz-admin-dns";

/// Returns `Some(exit code)` when this process was started as the helper.
pub fn handle(args: &[String]) -> Option<i32> {
    match args.get(1).map(String::as_str) {
        Some(STARTUP_FLAG) => return Some(startup(args)),
        Some(APO_FLAG) => return Some(apo(args)),
        Some(TWEAK_FLAG) => return Some(tweak(args)),
        Some(DNS_FLAG) => return Some(dns(args)),
        _ => {}
    }
    if args.get(1).map(String::as_str) != Some(FLAG) {
        return None;
    }
    let (Some(request_path), Some(report_path)) = (args.get(2), args.get(3)) else {
        return Some(2);
    };
    Some(run(request_path, report_path))
}

fn run(request_path: &str, report_path: &str) -> i32 {
    let Ok(text) = std::fs::read_to_string(request_path) else {
        return 3;
    };
    let Ok(request) = serde_json::from_str::<AdminRequest>(&text) else {
        return 4;
    };
    let Ok(rules) = RuleSet::builtin() else {
        return 5;
    };
    let env = SystemEnv::detect();
    let safety = Safety::for_windows(|name| std::env::var(name).ok());
    let result = clean(&CleanRequest {
        rules: &rules,
        rule_ids: &request.rule_ids,
        env: &env,
        safety: &safety,
        default_bin: &request.restore_bin,
        elevated: bpz_storage::win::is_elevated(),
        now: SystemTime::now(),
        label: &request.label,
    });
    let text = match result {
        Ok(report) => serde_json::to_string(&report),
        Err(error) => serde_json::to_string(&serde_json::json!({ "error": error.to_string() })),
    };
    match text.map(|t| std::fs::write(report_path, t)) {
        Ok(Ok(())) => 0,
        _ => 6,
    }
}

fn startup(args: &[String]) -> i32 {
    let (Some(id), Some(on)) = (args.get(2), args.get(3)) else { return 2 };
    if !id.starts_with("HKLM|") {
        return 3;
    }
    match bpz_core::optimize::startup::set_enabled(id, on == "1") {
        Ok(()) => 0,
        Err(_) => 4,
    }
}

fn apo(args: &[String]) -> i32 {
    use bpz_core::audio::mic;
    let (Some(name_file), Some(on)) = (args.get(2), args.get(3)) else { return 2 };
    let mic_name = std::fs::read_to_string(name_file).unwrap_or_default();
    let config_dir = std::path::Path::new(mic::APO_DIR).join("config");
    let config_file = config_dir.join("config.txt");
    let Ok(config) = std::fs::read_to_string(&config_file) else { return 3 };
    let result = if on == "1" {
        std::fs::write(config_dir.join(mic::INCLUDE), mic::preset(mic_name.trim()))
            .and_then(|_| match mic::with_include(&config) {
                Some(new) => std::fs::write(&config_file, new),
                None => Ok(()),
            })
    } else {
        std::fs::write(&config_file, mic::without_include(&config)).map(|_| {
            let _ = std::fs::remove_file(config_dir.join(mic::INCLUDE));
        })
    };
    if result.is_ok() { 0 } else { 4 }
}

type Values = Vec<(String, String, String, Option<String>)>;

fn tweak(args: &[String]) -> i32 {
    let (Some(id), Some(file)) = (args.get(2), args.get(3)) else { return 2 };
    let Some(tweak) = bpz_core::optimize::tweaks::find(id) else { return 3 };
    let Ok(text) = std::fs::read_to_string(file) else { return 3 };
    let Ok(values) = serde_json::from_str::<Values>(&text) else { return 3 };
    // `write` refuses anything that isn't one of this tweak's own values.
    match bpz_core::optimize::tweaks::write(tweak, &values) {
        Ok(()) => 0,
        Err(_) => 4,
    }
}

fn dns(args: &[String]) -> i32 {
    use bpz_core::cmd;
    let (Some(adapter), Some(servers)) = (args.get(2), args.get(3)) else { return 2 };
    let adapters = cmd::run("ipconfig", &["/all"]).map(|o| bpz_core::net::info::parse_ipconfig(&o)).unwrap_or_default();
    if !adapters.iter().any(|a| &a.name == adapter) {
        return 3;
    }
    let result = if servers == "auto" {
        cmd::run("netsh", &["interface", "ipv4", "set", "dnsservers", adapter, "dhcp"]).map(|_| ())
    } else {
        let Some(list) = bpz_core::net::dns::valid_servers(servers) else { return 3 };
        let first = list[0].to_string();
        let mut r = cmd::run("netsh", &["interface", "ipv4", "set", "dnsservers", adapter, "static", &first, "primary", "validate=no"]).map(|_| ());
        for (i, ip) in list.iter().enumerate().skip(1) {
            if r.is_ok() {
                let index = format!("index={}", i + 1);
                r = cmd::run("netsh", &["interface", "ipv4", "add", "dnsservers", adapter, &ip.to_string(), &index, "validate=no"]).map(|_| ());
            }
        }
        r
    };
    let _ = cmd::run("ipconfig", &["/flushdns"]);
    if result.is_ok() { 0 } else { 4 }
}

pub fn run_tweak_elevated(id: &str, values: &Values) -> bpz_core::error::Result<()> {
    let file = std::env::temp_dir().join(format!("bpz-tweak-{}.json", std::process::id()));
    std::fs::write(&file, serde_json::to_string(values).unwrap_or_default()).map_err(|e| bpz_core::HubError::io("Couldn't prepare the tweak", e))?;
    let result = elevated(&format!("{TWEAK_FLAG} {id} \"{}\"", file.display()));
    let _ = std::fs::remove_file(&file);
    result
}

pub fn run_dns_elevated(adapter: &str, servers: &str) -> bpz_core::error::Result<()> {
    elevated(&format!("{DNS_FLAG} \"{adapter}\" {servers}"))
}

fn elevated(args: &str) -> bpz_core::error::Result<()> {
    let exe = std::env::current_exe().map_err(|e| bpz_core::HubError::msg(e.to_string()))?;
    match bpz_storage::win::run_elevated_and_wait(&exe.display().to_string(), args) {
        Ok(0) => Ok(()),
        Ok(code) => Err(bpz_core::HubError::msg(format!("The admin step didn't finish (code {code})."))),
        Err(e) => Err(bpz_core::HubError::msg(e.to_string())),
    }
}

pub fn run_startup_elevated(id: &str, enabled: bool) -> bpz_core::error::Result<()> {
    if id.contains('"') {
        return Err(bpz_core::HubError::msg("Unknown startup app."));
    }
    elevated(&format!("{STARTUP_FLAG} \"{id}\" {}", if enabled { "1" } else { "0" }))
}

pub fn run_apo_elevated(mic_name: &str, remove: bool) -> bpz_core::error::Result<()> {
    let file = std::env::temp_dir().join(format!("bpz-mic-{}.txt", std::process::id()));
    std::fs::write(&file, mic_name).map_err(|e| bpz_core::HubError::io("Couldn't prepare the mic preset", e))?;
    let result = elevated(&format!("{APO_FLAG} \"{}\" {}", file.display(), if remove { "0" } else { "1" }));
    let _ = std::fs::remove_file(&file);
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn startup_helper_only_touches_all_users_entries() {
        assert_eq!(handle(&["x".into(), STARTUP_FLAG.into(), "HKCU|Run|Discord".into(), "0".into()]), Some(3));
        assert_eq!(handle(&["x".into(), APO_FLAG.into()]), Some(2));
        assert_eq!(handle(&["x".into(), TWEAK_FLAG.into(), "not-a-tweak".into(), "f".into()]), Some(3));
        assert_eq!(handle(&["x".into(), DNS_FLAG.into(), "No Such Adapter".into(), "1.1.1.1".into()]), Some(3));
    }

    #[test]
    fn ignores_normal_starts() {
        assert_eq!(handle(&["bpz-hub.exe".into()]), None);
        assert_eq!(handle(&["bpz-hub.exe".into(), "--other".into()]), None);
    }

    #[test]
    fn missing_arguments_fail_cleanly() {
        assert_eq!(handle(&["bpz-hub.exe".into(), FLAG.into()]), Some(2));
        assert_eq!(
            handle(&["x".into(), FLAG.into(), "/nope/req.json".into(), "/nope/rep.json".into()]),
            Some(3)
        );
    }

    #[test]
    fn runs_rules_and_writes_a_report() {
        let dir = std::env::temp_dir().join(format!("bpz-admin-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let request = dir.join("req.json");
        let report = dir.join("rep.json");
        std::fs::write(
            &request,
            serde_json::to_string(&AdminRequest {
                rule_ids: vec!["no-such-rule".into()],
                restore_bin: dir.join("bin"),
                label: "test".into(),
            })
            .unwrap(),
        )
        .unwrap();
        let code = handle(&[
            "x".into(),
            FLAG.into(),
            request.display().to_string(),
            report.display().to_string(),
        ]);
        assert_eq!(code, Some(0));
        let written = std::fs::read_to_string(&report).unwrap();
        assert!(written.contains("Unknown clean-up no-such-rule"));
        std::fs::remove_dir_all(dir).unwrap();
    }
}
