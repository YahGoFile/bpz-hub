//! Wain Hub engine for everything beyond Space Finder.
//!
//! Most Windows facts come from Windows' own tools (`powercfg`, `reg`, `netsh`,
//! `ipconfig`, `tracert`, `nvidia-smi`, `tasklist`) whose output is parsed here.
//! The parsers are plain functions with tests, so they're checked on any OS.

pub mod apps;
pub mod audio;
pub mod cmd;
pub mod error;
pub mod fivem;
pub mod games;
pub mod json_store;
pub mod net;
pub mod optimize;
pub mod process;
pub mod reg;
pub mod stats;
pub mod vdf;

pub use error::HubError;

/// Seconds since 1970.
pub fn now_secs() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}
