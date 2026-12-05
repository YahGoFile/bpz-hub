//! Audio: devices, per-app volume, Smart Mix and mic cleanup setup.
//! The Windows sound calls live in `win.rs`; the decisions are plain logic here.

pub mod mic;
pub mod smart_mix;
#[cfg(windows)]
mod win;

use crate::error::Result;
use serde::Serialize;

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Device {
    pub id: String,
    pub name: String,
    /// "output" or "input"
    pub kind: String,
    pub is_default: bool,
    pub volume: f32,
    pub muted: bool,
}

/// One app's sound on the default output.
#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Session {
    pub pid: u32,
    pub volume: f32,
    pub muted: bool,
    pub peak: f32,
}

#[cfg(windows)]
pub use win::{devices, sessions, set_app_mute, set_app_volume, set_device_mute, set_device_volume};

#[cfg(not(windows))]
mod fallback {
    use super::*;
    use crate::HubError;
    pub fn devices() -> Result<Vec<Device>> {
        Err(HubError::WindowsOnly)
    }
    pub fn sessions() -> Result<Vec<Session>> {
        Err(HubError::WindowsOnly)
    }
    pub fn set_device_volume(_id: &str, _v: f32) -> Result<()> {
        Err(HubError::WindowsOnly)
    }
    pub fn set_device_mute(_id: &str, _m: bool) -> Result<()> {
        Err(HubError::WindowsOnly)
    }
    pub fn set_app_volume(_pid: u32, _v: f32) -> Result<()> {
        Err(HubError::WindowsOnly)
    }
    pub fn set_app_mute(_pid: u32, _m: bool) -> Result<()> {
        Err(HubError::WindowsOnly)
    }
}
#[cfg(not(windows))]
pub use fallback::*;
