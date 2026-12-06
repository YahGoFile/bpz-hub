//! Talks to winget and reads its tables. winget pads columns to a fixed width,
//! so rows are cut at the header's column positions.

use crate::cmd;
use crate::error::{HubError, Result};
use serde::Serialize;
use std::io::{BufRead, BufReader, Read};
use std::process::Stdio;

pub const AGREE: &[&str] = &["--accept-source-agreements", "--disable-interactivity"];

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Package {
    pub name: String,
    pub id: String,
    pub version: String,
    /// Newer version, when an update is available.
    pub available: Option<String>,
    pub source: String,
}

/// Safe package ids only (they're passed to winget as one argument anyway).
pub fn valid_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 128 && id.chars().all(|c| c.is_ascii_alphanumeric() || ".-_+".contains(c)) && !id.contains("..")
}

/// winget redraws spinners with \r; keep only what's last on each line.
pub fn clean_line(line: &str) -> String {
    line.rsplit('\r').next().unwrap_or("").trim_end().to_string()
}

/// Reads the first table in winget output (search, list, upgrade).
pub fn parse_table(output: &str) -> Vec<Package> {
    let lines: Vec<String> = output.lines().map(clean_line).collect();
    let Some(sep) = lines.iter().position(|l| l.len() > 10 && l.chars().all(|c| c == '-')) else { return Vec::new() };
    let Some(header) = sep.checked_sub(1).and_then(|i| lines.get(i)) else { return Vec::new() };
    let header: Vec<char> = header.chars().collect();
    let col = |word: &str| -> Option<usize> {
        let text: String = header.iter().collect();
        text.find(&format!(" {word}")).map(|byte| text[..byte + 1].chars().count())
    };
    let (Some(id_at), Some(ver_at)) = (col("Id"), col("Version")) else { return Vec::new() };
    let avail_at = col("Available");
    let match_at = col("Match");
    let source_at = col("Source");
    let mut out = Vec::new();
    for line in &lines[sep + 1..] {
        if line.trim().is_empty() {
            break;
        }
        let chars: Vec<char> = line.chars().collect();
        if chars.len() <= id_at {
            continue;
        }
        let cut = |from: usize, to: Option<usize>| -> String {
            let end = to.unwrap_or(chars.len()).min(chars.len());
            if from >= end { String::new() } else { chars[from..end].iter().collect::<String>().trim().to_string() }
        };
        let after_ver = [avail_at, match_at, source_at].into_iter().flatten().min();
        let pkg = Package {
            name: cut(0, Some(id_at)),
            id: cut(id_at, Some(ver_at)),
            version: cut(ver_at, after_ver),
            available: avail_at.map(|a| cut(a, source_at)).filter(|s| !s.is_empty()),
            source: source_at.map(|s| cut(s, None)).unwrap_or_default(),
        };
        // Long ids get cut with "…" by winget: unusable for installing.
        // Footer lines ("2 upgrades available.") have no version column.
        if !pkg.id.is_empty() && !pkg.version.is_empty() && !pkg.id.ends_with('…') && !pkg.id.contains(' ') {
            out.push(pkg);
        }
    }
    out
}

/// "45%" in a progress line, if any.
pub fn progress_percent(line: &str) -> Option<f32> {
    let pct = line.rfind('%')?;
    let start = line[..pct].rfind(|c: char| !c.is_ascii_digit() && c != '.').map(|i| i + 1).unwrap_or(0);
    line[start..pct].parse::<f32>().ok().filter(|p| (0.0..=100.0).contains(p))
}

/// Plain words for how an install ended.
pub fn outcome(code: Option<i32>, output: &str) -> std::result::Result<String, String> {
    let lower = output.to_lowercase();
    if lower.contains("successfully installed") || lower.contains("successfully uninstalled") {
        return Ok("Done".into());
    }
    if lower.contains("already installed") || lower.contains("no newer package versions") || lower.contains("no available upgrade") {
        return Ok("Already up to date".into());
    }
    match code {
        Some(0) => Ok("Done".into()),
        _ if lower.contains("no package found") => Err("winget couldn't find that app.".into()),
        _ if lower.contains("cancel") || lower.contains("1602") => Err("The installer was cancelled.".into()),
        _ if lower.contains("hash does not match") => Err("The download didn't match what was expected, so it wasn't installed. Try again later.".into()),
        _ if lower.contains("is in use") || lower.contains("currently running") => Err("The app is open. Close it and try again.".into()),
        _ => {
            let tail: Vec<&str> = output.lines().map(str::trim).filter(|l| !l.is_empty() && progress_percent(l).is_none()).collect();
            let last: String = tail[tail.len().saturating_sub(2)..].join(" ").chars().take(240).collect();
            Err(if last.trim().is_empty() { "The installer stopped with an error.".into() } else { last.trim().to_string() })
        }
    }
}

pub fn version() -> Option<String> {
    cmd::run("winget", &["--version"]).ok().map(|v| v.trim().to_string()).filter(|v| v.starts_with('v'))
}

pub fn search(query: &str) -> Result<Vec<Package>> {
    let q: String = query.chars().take(80).collect();
    let out = cmd::run_lenient("winget", &["search", q.trim(), "--source", "winget", "--count", "40", AGREE[0], AGREE[1]])?;
    Ok(parse_table(&out))
}

pub fn installed() -> Result<Vec<Package>> {
    let out = cmd::run_lenient("winget", &["list", AGREE[0], AGREE[1]])?;
    Ok(parse_table(&out))
}

pub fn upgrades() -> Result<Vec<Package>> {
    let out = cmd::run_lenient("winget", &["upgrade", "--include-unknown", AGREE[0], AGREE[1]])?;
    Ok(parse_table(&out).into_iter().filter(|p| p.available.is_some()).collect())
}

/// "install", "upgrade" or "uninstall" one package, streaming progress (0-100).
pub fn run(action: &str, id: &str, progress: &dyn Fn(f32, &str)) -> Result<String> {
    if !valid_id(id) || !["install", "upgrade", "uninstall"].contains(&action) {
        return Err(HubError::msg("Unknown app."));
    }
    let mut args = vec![action, "--id", id, "--exact", "--silent", AGREE[0], AGREE[1]];
    if action != "uninstall" {
        args.push("--accept-package-agreements");
    }
    let mut child = cmd::hidden("winget")
        .args(&args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|_| HubError::msg("winget isn't available. Install \"App Installer\" from the Microsoft Store."))?;
    let mut all = String::new();
    if let Some(out) = child.stdout.take() {
        let mut reader = BufReader::new(out);
        let mut buf = Vec::new();
        // Split on \r and \n so spinner and progress updates arrive live.
        loop {
            buf.clear();
            let mut byte = [0u8; 1];
            let mut got = false;
            while reader.read(&mut byte).map(|n| n == 1).unwrap_or(false) {
                got = true;
                if byte[0] == b'\n' || byte[0] == b'\r' {
                    break;
                }
                buf.push(byte[0]);
            }
            if !got {
                break;
            }
            let line = String::from_utf8_lossy(&buf).trim().to_string();
            if line.is_empty() {
                continue;
            }
            match progress_percent(&line) {
                Some(p) => progress(p, ""),
                None => {
                    all.push_str(&line);
                    all.push('\n');
                    progress(-1.0, &line);
                }
            }
        }
    }
    if let Some(err) = child.stderr.take() {
        for l in BufReader::new(err).lines().map_while(std::result::Result::ok) {
            all.push_str(&l);
            all.push('\n');
        }
    }
    let status = child.wait().map_err(|e| HubError::msg(e.to_string()))?;
    outcome(status.code(), &all).map_err(HubError::msg)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_search_table_with_spinner_junk() {
        let out = "   - \r   \\ \r                                                                                                                        \rName                    Id                         Version       Match            Source\r\n------------------------------------------------------------------------------------------\nDiscord                 Discord.Discord            1.0.9180                       winget\nDiscord PTB             Discord.Discord.PTB        1.0.1130      Tag: discord     winget\nSome Very Long App Na…  Publisher.VeryLongPackage…  2.0                           winget\n";
        let p = parse_table(out);
        assert_eq!(p.len(), 2, "cut-off ids are skipped");
        assert_eq!(p[0].name, "Discord");
        assert_eq!(p[0].id, "Discord.Discord");
        assert_eq!(p[0].version, "1.0.9180");
        assert_eq!(p[1].id, "Discord.Discord.PTB");
        assert_eq!(p[1].source, "winget");
        assert!(p[0].available.is_none());
    }

    #[test]
    fn parses_upgrade_table_and_stops_at_the_footer() {
        let out = "Name               Id                    Version   Available  Source\n----------------------------------------------------------------------\nDiscord            Discord.Discord       1.0.9170  1.0.9180   winget\nGoogle Chrome      Google.Chrome         120.0.1   121.0.4    winget\n2 upgrades available.\n\nThe following packages have an upgrade available, but require explicit targeting for upgrade:\nName   Id   Version  Available  Source\n";
        let p = parse_table(out);
        assert_eq!(p.len(), 2, "footer line has no id column so it's skipped");
        assert_eq!(p[1].available.as_deref(), Some("121.0.4"));
        assert_eq!(p[1].version, "120.0.1");
    }

    #[test]
    fn progress_and_outcomes() {
        assert_eq!(progress_percent("  ██████▒▒▒▒  45%"), Some(45.0));
        assert_eq!(progress_percent("  12.5 MB / 80.0 MB"), None);
        assert_eq!(outcome(Some(0), "Successfully installed"), Ok("Done".into()));
        assert_eq!(outcome(Some(-1978335189), "Found an existing package already installed."), Ok("Already up to date".into()));
        assert!(outcome(Some(1), "No package found matching input criteria.").unwrap_err().contains("couldn't find"));
        assert!(!outcome(Some(5), "").unwrap_err().is_empty());
        assert!(valid_id("Notepad++.Notepad++") && valid_id("Microsoft.VCRedist.2015+.x64"));
        assert!(!valid_id("a b") && !valid_id("x;rm") && !valid_id("../x"));
    }
}
