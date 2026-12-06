//! Universal app installer on top of winget (Windows' own package manager):
//! search every app in Microsoft's catalogue, install, update, uninstall.

pub mod catalog;
pub mod winget;
