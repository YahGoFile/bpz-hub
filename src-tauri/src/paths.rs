//! Where Wain Hub keeps its own files (all under %LOCALAPPDATA%\com.bpz.hub).

use std::path::PathBuf;
use tauri::{AppHandle, Manager};

#[derive(Debug, Clone)]
pub struct AppPaths {
    pub data: PathBuf,
    pub restore_bin: PathBuf,
    pub snapshots: PathBuf,
    pub history: PathBuf,
}

impl AppPaths {
    pub fn resolve(app: &AppHandle) -> Result<Self, Box<dyn std::error::Error>> {
        let data = app.path().app_local_data_dir()?;
        std::fs::create_dir_all(&data)?;
        Ok(Self::under(data))
    }

    pub fn under(data: PathBuf) -> Self {
        AppPaths {
            restore_bin: data.join("restore-bin"),
            snapshots: data.join("space-snapshots"),
            history: data.join("history.jsonl"),
            data,
        }
    }

    /// The main restore bin plus the hidden one on every other drive.
    pub fn all_restore_bins(&self) -> Vec<PathBuf> {
        let mut bins = vec![self.restore_bin.clone()];
        for letter in b'A'..=b'Z' {
            let bin = PathBuf::from(format!("{}:\\.wain-restore", letter as char));
            if bin.is_dir() {
                bins.push(bin);
            }
        }
        bins
    }
}
