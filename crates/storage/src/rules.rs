//! "Quick wins": known space hogs (caches, temp files, leftovers) found by
//! rules in `rules/cleanup_rules.json`, measured, and cleaned into the
//! restore bin.

use crate::error::StorageError;
use crate::restore_bin::{bin_root_for, Batch, BatchWriter, RestoreBin, StashError};
use crate::safety::Safety;
use crate::util::{extension_of, join_segments, unix_secs};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

const BUILTIN_RULES: &str = include_str!("../rules/cleanup_rules.json");

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SafetyLevel {
    /// Ticked by default.
    Safe,
    /// Shown, but the user ticks it themselves.
    Review,
    /// Shown for information only; Wain Hub never cleans it.
    Info,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Rule {
    pub id: String,
    pub name: String,
    pub group: String,
    pub safety: SafetyLevel,
    #[serde(default)]
    pub admin: bool,
    pub paths: Vec<String>,
    #[serde(default)]
    pub min_age_days: u32,
    /// When set, only top-level files with these extensions count.
    #[serde(default)]
    pub extensions: Vec<String>,
    /// Names that are never cleaned, even inside the rule's folders.
    #[serde(default)]
    pub keep_names: Vec<String>,
    pub what: String,
    pub after: String,
    /// App to close for a full clean (files it has open are skipped).
    #[serde(default)]
    pub close_first: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuleSet {
    pub version: u32,
    pub rules: Vec<Rule>,
}

impl RuleSet {
    pub fn builtin() -> Result<RuleSet, StorageError> {
        Self::from_json(BUILTIN_RULES)
    }

    pub fn from_json(text: &str) -> Result<RuleSet, StorageError> {
        let set: RuleSet =
            serde_json::from_str(text).map_err(|e| StorageError::Rules(e.to_string()))?;
        set.validate()?;
        Ok(set)
    }

    fn validate(&self) -> Result<(), StorageError> {
        let mut seen = std::collections::HashSet::new();
        for rule in &self.rules {
            if !seen.insert(rule.id.as_str()) {
                return Err(StorageError::Rules(format!("rule id {} is used twice", rule.id)));
            }
            if rule.paths.is_empty() {
                return Err(StorageError::Rules(format!("rule {} has no paths", rule.id)));
            }
            for path in &rule.paths {
                let starts_ok = path.starts_with('%') || path.starts_with('{');
                if !starts_ok {
                    return Err(StorageError::Rules(format!(
                        "rule {} path {path} must start with a %VARIABLE% or {{token}}",
                        rule.id
                    )));
                }
                if path.contains("..") {
                    return Err(StorageError::Rules(format!("rule {} path uses ..", rule.id)));
                }
            }
        }
        Ok(())
    }

    pub fn get(&self, id: &str) -> Option<&Rule> {
        self.rules.iter().find(|rule| rule.id == id)
    }
}

// ---------------------------------------------------------------------------
// Where things are on this PC.

pub trait RuleEnv: Sync {
    fn var(&self, name: &str) -> Option<String>;
    fn steam_libraries(&self) -> Vec<PathBuf>;
}

/// Reads real environment variables and Steam's library list.
pub struct SystemEnv {
    steam: Vec<PathBuf>,
}

impl SystemEnv {
    pub fn detect() -> Self {
        let mut steam = Vec::new();
        let candidates = [
            std::env::var("ProgramFiles(x86)").ok().map(|p| format!("{p}\\Steam")),
            std::env::var("ProgramFiles").ok().map(|p| format!("{p}\\Steam")),
        ];
        for install in candidates.into_iter().flatten() {
            let vdf = join_segments(Path::new(&install), "steamapps\\libraryfolders.vdf");
            if let Ok(text) = fs::read_to_string(&vdf) {
                steam = parse_steam_libraries(&text);
                if steam.is_empty() {
                    steam.push(PathBuf::from(&install));
                }
                break;
            }
        }
        SystemEnv { steam }
    }
}

impl RuleEnv for SystemEnv {
    fn var(&self, name: &str) -> Option<String> {
        std::env::var(name).ok().filter(|v| !v.is_empty())
    }
    fn steam_libraries(&self) -> Vec<PathBuf> {
        self.steam.clone()
    }
}

/// Pulls every `"path" "..."` value out of Steam's `libraryfolders.vdf`.
pub fn parse_steam_libraries(text: &str) -> Vec<PathBuf> {
    let mut strings = Vec::new();
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '"' {
            continue;
        }
        let mut value = String::new();
        while let Some(c) = chars.next() {
            match c {
                '\\' => {
                    if let Some(next) = chars.next() {
                        value.push(next);
                    }
                }
                '"' => break,
                other => value.push(other),
            }
        }
        strings.push(value);
    }
    let mut paths = Vec::new();
    for pair in strings.windows(2) {
        if pair[0].eq_ignore_ascii_case("path") && !pair[1].is_empty() {
            let path = PathBuf::from(&pair[1]);
            if !paths.contains(&path) {
                paths.push(path);
            }
        }
    }
    paths
}

/// `*` matches any run of characters inside one folder name (case-insensitive).
pub fn glob_match(pattern: &str, name: &str) -> bool {
    let pattern = pattern.to_lowercase();
    let name = name.to_lowercase();
    let parts: Vec<&str> = pattern.split('*').collect();
    if parts.len() == 1 {
        return pattern == name;
    }
    let mut rest = name.as_str();
    for (i, part) in parts.iter().enumerate() {
        if part.is_empty() {
            continue;
        }
        if i == 0 {
            match rest.strip_prefix(part) {
                Some(r) => rest = r,
                None => return false,
            }
        } else if i == parts.len() - 1 {
            return rest.ends_with(part);
        } else {
            match rest.find(part) {
                Some(at) => rest = &rest[at + part.len()..],
                None => return false,
            }
        }
    }
    true
}

fn replace_vars(text: &str, env: &dyn RuleEnv) -> Option<String> {
    let mut out = String::new();
    let mut rest = text;
    while let Some(start) = rest.find('%') {
        out.push_str(&rest[..start]);
        let after = &rest[start + 1..];
        let end = after.find('%')?;
        let name = &after[..end];
        out.push_str(&env.var(name)?);
        rest = &after[end + 1..];
    }
    out.push_str(rest);
    Some(out)
}

/// Turns one rule path into real folders that exist on this PC.
pub fn expand_path(template: &str, env: &dyn RuleEnv) -> Vec<PathBuf> {
    let mut bases: Vec<String> = Vec::new();
    if let Some(rest) = template.strip_prefix("{steam}") {
        for library in env.steam_libraries() {
            bases.push(format!("{}{}", library.display(), rest));
        }
    } else {
        let mut text = template.to_string();
        if text.starts_with("{fivem}") {
            text = text.replacen("{fivem}", "%LOCALAPPDATA%\\FiveM\\FiveM.app", 1);
        }
        if text.starts_with("{locallow}") {
            text = text.replacen("{locallow}", "%USERPROFILE%\\AppData\\LocalLow", 1);
        }
        bases.push(text);
    }

    let mut results = Vec::new();
    for base in bases {
        let Some(text) = replace_vars(&base, env) else {
            continue;
        };
        let mut current: Vec<PathBuf> = vec![if text.starts_with('/') {
            PathBuf::from("/")
        } else {
            PathBuf::new()
        }];
        for (index, segment) in text.split(['\\', '/']).filter(|s| !s.is_empty()).enumerate() {
            let mut next = Vec::new();
            for path in &current {
                if index == 0 && segment.ends_with(':') {
                    next.push(PathBuf::from(format!("{segment}\\")));
                } else if segment.contains('*') {
                    if let Ok(entries) = fs::read_dir(path) {
                        for entry in entries.flatten() {
                            let is_dir = entry.file_type().map(|t| t.is_dir()).unwrap_or(false);
                            let name = entry.file_name().to_string_lossy().into_owned();
                            if is_dir && glob_match(segment, &name) {
                                next.push(entry.path());
                            }
                        }
                    }
                } else {
                    next.push(path.join(segment));
                }
            }
            current = next;
        }
        results.extend(current.into_iter().filter(|p| p.exists()));
    }
    results.sort();
    results.dedup();
    results
}

// ---------------------------------------------------------------------------
// Measuring.

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Size {
    pub bytes: u64,
    pub files: u64,
}

/// Total size of a file or folder (links skipped).
pub fn measure(path: &Path) -> Size {
    let Ok(meta) = fs::symlink_metadata(path) else {
        return Size::default();
    };
    if meta.file_type().is_symlink() {
        return Size::default();
    }
    if meta.is_file() {
        return Size {
            bytes: meta.len(),
            files: 1,
        };
    }
    let mut total = Size::default();
    let mut stack = vec![path.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let Ok(kind) = entry.file_type() else { continue };
            if kind.is_symlink() {
                continue;
            }
            if kind.is_dir() {
                stack.push(entry.path());
            } else if let Ok(meta) = entry.metadata() {
                total.bytes += meta.len();
                total.files += 1;
            }
        }
    }
    total
}

/// One thing a rule would move (a file or folder at the top of a target).
#[derive(Debug, Clone, PartialEq)]
pub struct Candidate {
    pub path: PathBuf,
    pub size: Size,
}

fn candidates_in(rule: &Rule, target: &Path, now: SystemTime) -> Vec<Candidate> {
    let Ok(meta) = fs::symlink_metadata(target) else {
        return Vec::new();
    };
    if meta.is_file() {
        return vec![Candidate {
            path: target.to_path_buf(),
            size: Size {
                bytes: meta.len(),
                files: 1,
            },
        }];
    }
    let Ok(entries) = fs::read_dir(target) else {
        return Vec::new();
    };
    let cutoff = unix_secs(now).unwrap_or(0) - i64::from(rule.min_age_days) * 86_400;
    let mut out = Vec::new();
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if rule.keep_names.iter().any(|keep| keep.eq_ignore_ascii_case(&name)) {
            continue;
        }
        let Ok(kind) = entry.file_type() else { continue };
        if kind.is_symlink() {
            continue;
        }
        if !rule.extensions.is_empty() {
            let matches = kind.is_file()
                && extension_of(&name)
                    .is_some_and(|ext| rule.extensions.iter().any(|e| e.eq_ignore_ascii_case(&ext)));
            if !matches {
                continue;
            }
        }
        if rule.min_age_days > 0 {
            let modified = entry
                .metadata()
                .ok()
                .and_then(|m| m.modified().ok())
                .and_then(unix_secs);
            if modified.is_none_or(|m| m > cutoff) {
                continue;
            }
        }
        let path = entry.path();
        let size = measure(&path);
        out.push(Candidate { path, size });
    }
    out
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TargetFinding {
    pub path: String,
    pub bytes: u64,
    pub files: u64,
    pub items: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Finding {
    pub rule: Rule,
    pub bytes: u64,
    pub files: u64,
    pub targets: Vec<TargetFinding>,
}

/// Measures every rule. Rules with nothing to clean are left out.
pub fn find_all(rules: &RuleSet, env: &dyn RuleEnv, now: SystemTime) -> Vec<Finding> {
    let mut findings: Vec<Finding> = rules
        .rules
        .par_iter()
        .filter_map(|rule| {
            let mut targets = Vec::new();
            for template in &rule.paths {
                for target in expand_path(template, env) {
                    let candidates = candidates_in(rule, &target, now);
                    let bytes: u64 = candidates.iter().map(|c| c.size.bytes).sum();
                    if bytes == 0 {
                        continue;
                    }
                    targets.push(TargetFinding {
                        path: target.display().to_string(),
                        bytes,
                        files: candidates.iter().map(|c| c.size.files).sum(),
                        items: candidates.len() as u64,
                    });
                }
            }
            if targets.is_empty() {
                return None;
            }
            Some(Finding {
                rule: rule.clone(),
                bytes: targets.iter().map(|t| t.bytes).sum(),
                files: targets.iter().map(|t| t.files).sum(),
                targets,
            })
        })
        .collect();
    findings.sort_by_key(|item| std::cmp::Reverse(item.bytes));
    findings
}

// ---------------------------------------------------------------------------
// Cleaning.

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanReport {
    /// One restore-bin batch per drive; Undo restores all of them.
    pub batches: Vec<Batch>,
    pub cleaned_bytes: u64,
    pub cleaned_items: u64,
    /// Files a running app has open. "Close Discord to clear the rest."
    pub in_use_items: u64,
    pub in_use_bytes: u64,
    pub in_use_apps: Vec<String>,
    /// Things the safety check refused (should never happen with built-in rules).
    pub refused: Vec<String>,
    /// Rules skipped because they need admin and Wain Hub isn't elevated.
    pub needs_admin: Vec<String>,
    pub errors: Vec<String>,
}

pub struct CleanRequest<'a> {
    pub rules: &'a RuleSet,
    pub rule_ids: &'a [String],
    pub env: &'a dyn RuleEnv,
    pub safety: &'a Safety,
    pub default_bin: &'a Path,
    pub elevated: bool,
    pub now: SystemTime,
    pub label: &'a str,
}

pub fn clean(request: &CleanRequest) -> Result<CleanReport, StorageError> {
    let mut report = CleanReport::default();
    let created = unix_secs(request.now).unwrap_or(0);
    let mut writers: HashMap<PathBuf, BatchWriter> = HashMap::new();

    for id in request.rule_ids {
        let Some(rule) = request.rules.get(id) else {
            report.errors.push(format!("Unknown clean-up {id}."));
            continue;
        };
        if rule.safety == SafetyLevel::Info {
            report.refused.push(format!("{} is information only.", rule.name));
            continue;
        }
        if rule.admin && !request.elevated {
            report.needs_admin.push(rule.name.clone());
            continue;
        }
        let mut rule_had_in_use = false;
        for template in &rule.paths {
            for target in expand_path(template, request.env) {
                for candidate in candidates_in(rule, &target, request.now) {
                    if let Err(reason) = request.safety.check_clean(&candidate.path) {
                        report.refused.push(reason);
                        continue;
                    }
                    let bin_root = bin_root_for(&candidate.path, request.default_bin);
                    if !writers.contains_key(&bin_root) {
                        let bin = RestoreBin::open(&bin_root)?;
                        writers.insert(bin_root.clone(), bin.begin(request.label, created)?);
                    }
                    let Some(writer) = writers.get_mut(&bin_root) else {
                        continue;
                    };
                    match writer.stash(&candidate.path, candidate.size.bytes) {
                        Ok(()) => {
                            report.cleaned_bytes += candidate.size.bytes;
                            report.cleaned_items += 1;
                        }
                        Err(StashError::InUse) => {
                            report.in_use_items += 1;
                            report.in_use_bytes += candidate.size.bytes;
                            rule_had_in_use = true;
                        }
                        Err(StashError::OtherDrive) => report.errors.push(format!(
                            "{} is on a drive Wain Hub can't make a restore bin on.",
                            candidate.path.display()
                        )),
                        Err(StashError::Other(error)) => report
                            .errors
                            .push(format!("{}: {error}", candidate.path.display())),
                    }
                }
            }
        }
        if rule_had_in_use {
            if let Some(app) = &rule.close_first {
                if !report.in_use_apps.contains(app) {
                    report.in_use_apps.push(app.clone());
                }
            }
        }
    }

    for (_, writer) in writers {
        if let Some(batch) = writer.finish()? {
            report.batches.push(batch);
        }
    }
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    struct TestEnv {
        vars: HashMap<String, String>,
        steam: Vec<PathBuf>,
    }

    impl RuleEnv for TestEnv {
        fn var(&self, name: &str) -> Option<String> {
            self.vars.get(name).cloned()
        }
        fn steam_libraries(&self) -> Vec<PathBuf> {
            self.steam.clone()
        }
    }

    fn env_for(root: &Path) -> TestEnv {
        let mut vars = HashMap::new();
        vars.insert("LOCALAPPDATA".into(), root.join("Local").display().to_string());
        vars.insert("USERPROFILE".into(), root.join("Ray").display().to_string());
        vars.insert("TEMP".into(), root.join("Temp").display().to_string());
        TestEnv {
            vars,
            steam: vec![root.join("SteamLibrary")],
        }
    }

    fn write(path: &Path, bytes: usize) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, vec![1u8; bytes]).unwrap();
    }

    fn safety_for(root: &Path) -> Safety {
        Safety::new(vec![root.join("Windows")], vec![], vec![root.join("Ray")])
    }

    #[test]
    fn builtin_rules_load_and_validate() {
        let rules = RuleSet::builtin().unwrap();
        assert!(rules.rules.len() >= 20);
        let fivem = rules.get("fivem-cache").unwrap();
        assert_eq!(fivem.safety, SafetyLevel::Safe);
        assert!(fivem.keep_names.iter().any(|n| n == "game-storage"));
        assert!(rules
            .rules
            .iter()
            .filter(|r| r.safety == SafetyLevel::Info)
            .all(|r| !r.what.is_empty()));
    }

    #[test]
    fn broken_rules_are_rejected() {
        let twice = r#"{"version":1,"rules":[
            {"id":"a","name":"A","group":"g","safety":"safe","paths":["%TEMP%"],"what":"w","after":"a"},
            {"id":"a","name":"B","group":"g","safety":"safe","paths":["%TEMP%"],"what":"w","after":"a"}]}"#;
        assert!(RuleSet::from_json(twice).is_err());
        let absolute = r#"{"version":1,"rules":[
            {"id":"a","name":"A","group":"g","safety":"safe","paths":["C:\\Windows"],"what":"w","after":"a"}]}"#;
        assert!(RuleSet::from_json(absolute).is_err());
    }

    #[test]
    fn steam_library_file_is_parsed() {
        let vdf = r#""libraryfolders"
{
	"0"
	{
		"path"		"C:\\Program Files (x86)\\Steam"
		"label"		""
	}
	"1"
	{
		"path"		"D:\\SteamLibrary"
		"apps" { "252950" "123" }
	}
}"#;
        let libraries = parse_steam_libraries(vdf);
        assert_eq!(
            libraries,
            vec![
                PathBuf::from("C:\\Program Files (x86)\\Steam"),
                PathBuf::from("D:\\SteamLibrary")
            ]
        );
    }

    #[test]
    fn globs_match_parts_of_names() {
        assert!(glob_match("webcache*", "webcache_4430"));
        assert!(glob_match("*", "Default"));
        assert!(glob_match("Profile *", "profile 2"));
        assert!(glob_match("*cache", "DXCache"));
        assert!(!glob_match("webcache*", "cache"));
    }

    #[test]
    fn paths_expand_tokens_variables_and_wildcards() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fs::create_dir_all(root.join("Local/FiveM/FiveM.app/data/cache")).unwrap();
        fs::create_dir_all(root.join("Local/Google/Chrome/User Data/Default/Cache")).unwrap();
        fs::create_dir_all(root.join("Local/Google/Chrome/User Data/Profile 1/Cache")).unwrap();
        fs::create_dir_all(root.join("SteamLibrary/steamapps/shadercache")).unwrap();
        let env = env_for(root);

        assert_eq!(
            expand_path("{fivem}\\data\\cache", &env),
            vec![root.join("Local/FiveM/FiveM.app/data/cache")]
        );
        assert_eq!(
            expand_path("%LOCALAPPDATA%\\Google\\Chrome\\User Data\\*\\Cache", &env).len(),
            2
        );
        assert_eq!(expand_path("{steam}\\steamapps\\shadercache", &env).len(), 1);
        // Unknown variables and missing folders give nothing.
        assert!(expand_path("%NOPE%\\x", &env).is_empty());
        assert!(expand_path("%LOCALAPPDATA%\\NVIDIA\\DXCache", &env).is_empty());
    }

    #[test]
    fn findings_respect_keep_names_ages_and_extensions() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let data = root.join("Local/FiveM/FiveM.app/data");
        write(&data.join("server-cache/a.rpf"), 300);
        write(&data.join("cache/b.bin"), 200);
        write(&data.join("cache/game-storage/gta.rpf"), 9_000);
        write(&root.join("Ray/Downloads/setup.exe"), 50);
        write(&root.join("Ray/Downloads/photo.jpg"), 70);

        let mut rules = RuleSet::builtin().unwrap();
        rules.rules.retain(|r| r.id == "fivem-cache" || r.id == "old-installers");
        let env = env_for(root);

        // Pretend it's 40 days from now, so the installer counts as old.
        let later = SystemTime::now() + Duration::from_secs(40 * 86_400);
        let findings = find_all(&rules, &env, later);
        let fivem = findings.iter().find(|f| f.rule.id == "fivem-cache").unwrap();
        assert_eq!(fivem.bytes, 500, "game-storage must not be counted");
        let installers = findings.iter().find(|f| f.rule.id == "old-installers").unwrap();
        assert_eq!(installers.bytes, 50, "only .exe counts, not .jpg");

        // Today the installer is too new.
        let today = find_all(&rules, &env, SystemTime::now());
        assert!(today.iter().all(|f| f.rule.id != "old-installers"));
    }

    #[test]
    fn clean_moves_to_restore_bin_and_undo_brings_it_back() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let data = root.join("Local/FiveM/FiveM.app/data");
        write(&data.join("server-cache/a.rpf"), 300);
        write(&data.join("cache/game-storage/gta.rpf"), 9_000);
        let rules = RuleSet::builtin().unwrap();
        let env = env_for(root);
        let safety = safety_for(root);
        let bin_dir = root.join("bin");
        let ids = vec!["fivem-cache".to_string(), "windows-temp-system".to_string()];

        let report = clean(&CleanRequest {
            rules: &rules,
            rule_ids: &ids,
            env: &env,
            safety: &safety,
            default_bin: &bin_dir,
            elevated: false,
            now: SystemTime::now(),
            label: "Quick wins",
        })
        .unwrap();

        assert_eq!(report.cleaned_bytes, 300);
        assert_eq!(report.cleaned_items, 1);
        assert_eq!(report.needs_admin, vec!["Windows temp files".to_string()]);
        assert!(!data.join("server-cache/a.rpf").exists());
        assert!(data.join("cache/game-storage/gta.rpf").exists());
        assert_eq!(report.batches.len(), 1);

        let bin = RestoreBin::open(&bin_dir).unwrap();
        let restored = bin.restore(&report.batches[0].id).unwrap();
        assert_eq!(restored.restored, 1);
        assert!(data.join("server-cache/a.rpf").exists());
    }

    #[test]
    fn info_rules_never_clean() {
        let dir = tempfile::tempdir().unwrap();
        let rules = RuleSet::builtin().unwrap();
        let env = env_for(dir.path());
        let ids = vec!["page-file".to_string()];
        let report = clean(&CleanRequest {
            rules: &rules,
            rule_ids: &ids,
            env: &env,
            safety: &safety_for(dir.path()),
            default_bin: &dir.path().join("bin"),
            elevated: true,
            now: SystemTime::now(),
            label: "x",
        })
        .unwrap();
        assert_eq!(report.cleaned_items, 0);
        assert_eq!(report.refused.len(), 1);
    }
}
