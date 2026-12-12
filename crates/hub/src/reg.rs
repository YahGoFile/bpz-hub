//! Reads the registry through `reg query`, whose output is easy to parse and
//! test. (Writes go through `reg add` in the modules that need them.)

use crate::cmd;
use crate::error::Result;

#[derive(Debug, Clone, PartialEq)]
pub struct RegValue {
    pub key: String,
    pub name: String,
    pub kind: String,
    pub data: String,
}

/// Parses `reg query <key>` output (one key or several with /s).
pub fn parse_query(output: &str) -> Vec<RegValue> {
    let mut out = Vec::new();
    let mut key = String::new();
    for line in output.lines() {
        if line.starts_with("HKEY_") {
            key = line.trim().to_string();
            continue;
        }
        let trimmed = line.trim_start();
        if trimmed.is_empty() || !line.starts_with("    ") {
            continue;
        }
        // "    Name    REG_SZ    data" (name may contain single spaces).
        let Some(type_at) = trimmed.find("    REG_") else { continue };
        let name = trimmed[..type_at].trim().to_string();
        let rest = trimmed[type_at..].trim_start();
        let (kind, data) = match rest.find("    ") {
            Some(i) => (rest[..i].to_string(), rest[i..].trim().to_string()),
            None => (rest.trim().to_string(), String::new()),
        };
        out.push(RegValue { key: key.clone(), name: if name == "(Default)" { String::new() } else { name }, kind, data });
    }
    out
}

/// `reg query`; a missing key is an empty list, not an error.
pub fn query(key: &str) -> Vec<RegValue> {
    cmd::run("reg", &["query", key]).map(|o| parse_query(&o)).unwrap_or_default()
}

pub fn value(key: &str, name: &str) -> Option<String> {
    cmd::run("reg", &["query", key, "/v", name])
        .ok()
        .and_then(|o| parse_query(&o).into_iter().find(|v| v.name.eq_ignore_ascii_case(name)).map(|v| v.data))
}

pub fn set_binary(key: &str, name: &str, hex: &str) -> Result<()> {
    cmd::run("reg", &["add", key, "/v", name, "/t", "REG_BINARY", "/d", hex, "/f"]).map(|_| ())
}

pub fn set_string(key: &str, name: &str, data: &str) -> Result<()> {
    cmd::run("reg", &["add", key, "/v", name, "/t", "REG_SZ", "/d", data, "/f"]).map(|_| ())
}

pub fn delete_value(key: &str, name: &str) -> Result<()> {
    cmd::run("reg", &["delete", key, "/v", name, "/f"]).map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_values_with_spaces_and_empty_data() {
        let out = "\nHKEY_CURRENT_USER\\Software\\Microsoft\\Windows\\CurrentVersion\\Run\n    Discord    REG_SZ    \"C:\\Users\\R\\AppData\\Local\\Discord\\Update.exe\" --processStart Discord.exe\n    Steam Client    REG_SZ    \"C:\\Program Files (x86)\\Steam\\steam.exe\" -silent\n    (Default)    REG_SZ    \n    Flag    REG_BINARY    030000000000000000000000\n\n";
        let v = parse_query(out);
        assert_eq!(v.len(), 4);
        assert_eq!(v[0].name, "Discord");
        assert!(v[0].data.starts_with("\"C:\\Users"));
        assert_eq!(v[1].name, "Steam Client");
        assert_eq!(v[2].name, "");
        assert_eq!(v[3].kind, "REG_BINARY");
        assert_eq!(v[3].data, "030000000000000000000000");
        assert!(v[0].key.ends_with("\\Run"));
    }
}
