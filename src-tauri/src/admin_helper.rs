//! Admin only when needed (see Standards): BPZ Hub itself never runs as
//! admin. For clean-ups that need it (Windows temp, Windows Update files) it
//! starts a second copy of itself as admin with
//! `--bpz-admin-clean <request.json> <report.json>`, which runs only the
//! named *built-in* rules and exits. The request can't name paths, so even a
//! tampered request file can only run BPZ Hub's own rules.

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

/// Returns `Some(exit code)` when this process was started as the helper.
pub fn handle(args: &[String]) -> Option<i32> {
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

#[cfg(test)]
mod tests {
    use super::*;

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
