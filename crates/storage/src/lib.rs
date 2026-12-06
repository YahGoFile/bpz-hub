//! Space Finder engine for Wain Hub.
//!
//! Everything here is plain Rust so it can be unit-tested on any OS.
//! Code that talks to Windows directly lives behind `cfg(windows)` (and the
//! `win-typecheck` feature, which type-checks it on other systems).
//!
//! Safety model (see `safety.rs`):
//! - Cleanup rules only ever touch what is *inside* their own target folders,
//!   and the contents go to Wain Hub's restore bin for 24 hours first.
//! - Files the user picks (big files, duplicates) go to the Windows Recycle Bin.
//! - Protected places (Windows, Program Files, FiveM `game-storage`, drive
//!   roots, page/hibernate files) are refused, whatever the caller asks.

pub mod category;
pub mod drives;
pub mod dupes;
pub mod error;
pub mod history;
pub mod recycle;
pub mod restore_bin;
pub mod rules;
pub mod safety;
pub mod scan;
pub mod snapshot;
pub mod trash_files;
pub mod util;
pub mod win;

pub use error::StorageError;
