//! Small JSON files in Wain Hub's data folder (settings, history).

use crate::error::{HubError, Result};
use serde::{de::DeserializeOwned, Serialize};
use std::fs;
use std::path::Path;

/// Missing or damaged file = default value (never blocks the app).
pub fn load<T: DeserializeOwned + Default>(path: &Path) -> T {
    fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

/// Writes to a temp file then renames, so a crash never leaves half a file.
pub fn save<T: Serialize>(path: &Path, value: &T) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| HubError::io("Couldn't create the data folder", e))?;
    }
    let text = serde_json::to_string_pretty(value).map_err(|e| HubError::msg(e.to_string()))?;
    let temp = path.with_extension("tmp");
    fs::write(&temp, text).map_err(|e| HubError::io("Couldn't save settings", e))?;
    fs::rename(&temp, path).map_err(|e| HubError::io("Couldn't save settings", e))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::Deserialize;

    #[derive(Serialize, Deserialize, Default, PartialEq, Debug)]
    struct Thing {
        n: u32,
    }

    #[test]
    fn round_trips_and_defaults() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a/b.json");
        assert_eq!(load::<Thing>(&path), Thing::default());
        save(&path, &Thing { n: 7 }).unwrap();
        assert_eq!(load::<Thing>(&path), Thing { n: 7 });
        fs::write(&path, "{broken").unwrap();
        assert_eq!(load::<Thing>(&path), Thing::default());
    }
}
