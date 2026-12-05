//! Sends files the user picked (biggest files, duplicates, folders) to the
//! Windows Recycle Bin, so they can always be restored from there.

use crate::safety::Safety;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrashReport {
    pub moved: Vec<String>,
    pub bytes: u64,
    pub refused: Vec<String>,
    pub failed: Vec<String>,
}

/// Splits paths into "allowed" and plain-English refusals.
pub fn vet(paths: &[String], safety: &Safety) -> (Vec<PathBuf>, Vec<String>) {
    let mut allowed = Vec::new();
    let mut refused = Vec::new();
    for path in paths {
        let path_buf = PathBuf::from(path);
        match safety.check_user_delete(&path_buf) {
            Ok(()) if path_buf.exists() => allowed.push(path_buf),
            Ok(()) => refused.push(format!("{path} isn't there any more.")),
            Err(reason) => refused.push(reason),
        }
    }
    (allowed, refused)
}

pub fn send_to_recycle_bin(paths: &[String], safety: &Safety) -> TrashReport {
    let (allowed, refused) = vet(paths, safety);
    let mut report = TrashReport {
        refused,
        ..TrashReport::default()
    };
    for path in allowed {
        let size = crate::rules::measure(&path).bytes;
        match trash::delete(&path) {
            Ok(()) => {
                report.moved.push(path.display().to_string());
                report.bytes += size;
            }
            Err(error) => report
                .failed
                .push(format!("{}: {error}", display_name(&path))),
        }
    }
    report
}

fn display_name(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.display().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn protected_and_missing_paths_are_refused_before_anything_moves() {
        let dir = tempfile::tempdir().unwrap();
        let keep = dir.path().join("Windows");
        std::fs::create_dir_all(&keep).unwrap();
        std::fs::write(keep.join("explorer.exe"), b"x").unwrap();
        let safety = Safety::new(vec![keep.clone()], vec![], vec![]);
        let file = dir.path().join("old.iso");
        std::fs::write(&file, b"iso").unwrap();
        let (allowed, refused) = vet(
            &[
                keep.join("explorer.exe").display().to_string(),
                dir.path().join("missing.bin").display().to_string(),
                file.display().to_string(),
            ],
            &safety,
        );
        assert_eq!(allowed, vec![file]);
        assert_eq!(refused.len(), 2);
    }
}
