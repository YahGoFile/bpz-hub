use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// Seconds since 1970, or `None` for times before it.
pub fn unix_secs(time: SystemTime) -> Option<i64> {
    time.duration_since(UNIX_EPOCH)
        .ok()
        .map(|d| d.as_secs() as i64)
}

pub fn now_secs() -> i64 {
    unix_secs(SystemTime::now()).unwrap_or(0)
}

/// Lower-cased path text with one separator style, for comparing paths the
/// way Windows does (case-insensitive, `\` and `/` are the same).
pub fn path_key(path: &Path) -> String {
    let mut text = path.to_string_lossy().replace('/', "\\").to_lowercase();
    while text.len() > 3 && text.ends_with('\\') {
        text.pop();
    }
    text
}

/// True when `inner` is `outer` or sits somewhere inside it.
pub fn is_inside(inner: &Path, outer: &Path) -> bool {
    let inner_key = path_key(inner);
    let outer_key = path_key(outer);
    if inner_key == outer_key {
        return true;
    }
    let with_sep = if outer_key.ends_with('\\') {
        outer_key
    } else {
        format!("{outer_key}\\")
    };
    inner_key.starts_with(&with_sep)
}

/// Joins a rule-style path (`a\b/c`) onto a base, one segment at a time,
/// so the same rule text works on Windows and in tests on other systems.
pub fn join_segments(base: &Path, rest: &str) -> PathBuf {
    let mut out = base.to_path_buf();
    for segment in rest.split(['\\', '/']).filter(|s| !s.is_empty()) {
        out.push(segment);
    }
    out
}

/// Number of "real" folder levels below the root (`C:\` is 0, `C:\Users` is 1).
/// Works on Windows-style text on any OS, so tests behave like the real PC.
pub fn depth_below_root(path: &Path) -> usize {
    path_key(path)
        .split('\\')
        .filter(|segment| !segment.is_empty())
        .filter(|segment| !(segment.len() == 2 && segment.ends_with(':')))
        .count()
}

/// The drive part of a Windows path (`c:`), lower-cased. `None` elsewhere.
pub fn drive_of(path: &Path) -> Option<String> {
    let text = path.to_string_lossy();
    let bytes = text.as_bytes();
    if bytes.len() >= 2 && bytes[1] == b':' && bytes[0].is_ascii_alphabetic() {
        Some(text[..2].to_lowercase())
    } else {
        None
    }
}

/// Splits a file name into stem and extension (extension lower-cased, no dot).
pub fn extension_of(name: &str) -> Option<String> {
    let dot = name.rfind('.')?;
    if dot == 0 || dot + 1 == name.len() {
        return None;
    }
    Some(name[dot + 1..].to_ascii_lowercase())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn path_key_ignores_case_and_separators() {
        assert_eq!(
            path_key(Path::new("C:/Users/Ray/AppData/")),
            "c:\\users\\ray\\appdata"
        );
        assert_eq!(path_key(Path::new("C:\\")), "c:\\");
    }

    #[test]
    fn inside_checks_whole_segments() {
        let base = Path::new("C:\\Windows");
        assert!(is_inside(Path::new("c:\\windows\\temp"), base));
        assert!(is_inside(Path::new("C:\\Windows"), base));
        assert!(!is_inside(Path::new("C:\\WindowsApps\\x"), base));
        assert!(!is_inside(Path::new("C:\\"), base));
    }

    #[test]
    fn join_handles_both_separators() {
        let joined = join_segments(Path::new("/tmp/base"), "a\\b/c");
        assert_eq!(joined, Path::new("/tmp/base/a/b/c"));
    }

    #[test]
    fn drive_and_extension() {
        assert_eq!(drive_of(Path::new("D:\\Games")), Some("d:".into()));
        assert_eq!(drive_of(Path::new("/home/ray")), None);
        assert_eq!(extension_of("Movie.MKV"), Some("mkv".into()));
        assert_eq!(extension_of(".gitignore"), None);
        assert_eq!(extension_of("noext"), None);
    }

    #[test]
    fn depth_counts_folders_below_the_drive() {
        assert_eq!(depth_below_root(Path::new("C:\\")), 0);
        assert_eq!(depth_below_root(Path::new("D:")), 0);
        assert_eq!(depth_below_root(Path::new("C:\\pagefile.sys")), 1);
        assert_eq!(depth_below_root(Path::new("C:\\Users\\Ray")), 2);
        assert_eq!(depth_below_root(Path::new("/tmp/x")), 2);
    }
}
