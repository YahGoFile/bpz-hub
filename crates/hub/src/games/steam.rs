//! Steam library from Steam's own files (no Steam login, no web calls).

use super::{Game, Source};
use crate::vdf;
use std::fs;
use std::path::{Path, PathBuf};

/// Not games: runtimes and tools Steam installs.
const SKIP_IDS: &[&str] = &["228980", "1070560", "1391110", "1628350", "1493710", "250820"];

/// Steam's folder: from the registry, else the usual place.
pub fn find_root() -> Option<PathBuf> {
    let from_reg = crate::reg::value("HKCU\\Software\\Valve\\Steam", "SteamPath").map(|p| PathBuf::from(p.replace('/', "\\")));
    from_reg
        .into_iter()
        .chain([PathBuf::from("C:\\Program Files (x86)\\Steam"), PathBuf::from("C:\\Program Files\\Steam")])
        .find(|p| p.join("steamapps").is_dir())
}

/// Every library folder (C:, D: ...) listed in libraryfolders.vdf.
pub fn library_folders(root: &Path) -> Vec<PathBuf> {
    let mut out = vec![root.to_path_buf()];
    if let Ok(text) = fs::read_to_string(root.join("steamapps").join("libraryfolders.vdf")) {
        let v = vdf::parse(&text);
        if let Some(block) = v.get("libraryfolders") {
            for (_, lib) in block.entries() {
                if let Some(path) = lib.str_at(&["path"]) {
                    let p = PathBuf::from(path.replace("\\\\", "\\"));
                    if !out.iter().any(|o| o.to_string_lossy().eq_ignore_ascii_case(&p.to_string_lossy())) {
                        out.push(p);
                    }
                }
            }
        }
    }
    out
}

/// Last played + minutes played per app id, from the most recent Steam user.
pub fn user_stats(root: &Path) -> std::collections::HashMap<String, (Option<i64>, Option<u64>)> {
    let mut out = std::collections::HashMap::new();
    let Ok(users) = fs::read_dir(root.join("userdata")) else { return out };
    let newest = users
        .flatten()
        .map(|u| u.path().join("config").join("localconfig.vdf"))
        .filter(|p| p.is_file())
        .max_by_key(|p| fs::metadata(p).and_then(|m| m.modified()).ok());
    let Some(file) = newest else { return out };
    let Ok(text) = fs::read_to_string(file) else { return out };
    let v = vdf::parse(&text);
    if let Some(apps) = v.path(&["UserLocalConfigStore", "Software", "Valve", "Steam", "apps"]) {
        for (id, app) in apps.entries() {
            let last = app.num_at(&["LastPlayed"]).filter(|t| *t > 0);
            let mins = app.num_at(&["Playtime"]).map(|m| m.max(0) as u64);
            out.insert(id.to_string(), (last, mins));
        }
    }
    out
}

/// Steam keeps cover art locally; the layout changed over the years.
pub fn cover_for(root: &Path, app_id: &str) -> Option<PathBuf> {
    let cache = root.join("appcache").join("librarycache");
    let flat = cache.join(format!("{app_id}_library_600x900.jpg"));
    if flat.is_file() {
        return Some(flat);
    }
    let dir = cache.join(app_id);
    let direct = dir.join("library_600x900.jpg");
    if direct.is_file() {
        return Some(direct);
    }
    fs::read_dir(&dir).ok()?.flatten().map(|e| e.path().join("library_600x900.jpg")).find(|p| p.is_file())
}

/// One appmanifest_*.acf into a game.
pub fn parse_manifest(text: &str, library: &Path) -> Option<Game> {
    let v = vdf::parse(text);
    let state = v.get("AppState")?;
    let id = state.str_at(&["appid"])?.to_string();
    let name = state.str_at(&["name"])?.to_string();
    if SKIP_IDS.contains(&id.as_str()) || name.starts_with("Steamworks") || name.starts_with("Proton") || name.starts_with("Steam Linux Runtime") {
        return None;
    }
    let installdir = state.str_at(&["installdir"])?;
    Some(Game {
        id: format!("steam:{id}"),
        source: Source::Steam,
        name,
        install_dir: library.join("steamapps").join("common").join(installdir),
        size: state.num_at(&["SizeOnDisk"]).unwrap_or(0).max(0) as u64,
        last_played: state.num_at(&["LastPlayed"]).filter(|t| *t > 0),
        playtime_mins: None,
        cover: None,
        launch: format!("steam://rungameid/{id}"),
    })
}

pub fn games(root: &Path) -> Vec<Game> {
    let stats = user_stats(root);
    let mut out = Vec::new();
    for library in library_folders(root) {
        let Ok(entries) = fs::read_dir(library.join("steamapps")) else { continue };
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if !(name.starts_with("appmanifest_") && name.ends_with(".acf")) {
                continue;
            }
            let Ok(text) = fs::read_to_string(entry.path()) else { continue };
            if let Some(mut game) = parse_manifest(&text, &library) {
                let app_id = game.id.trim_start_matches("steam:").to_string();
                if let Some((last, mins)) = stats.get(&app_id) {
                    game.last_played = last.or(game.last_played);
                    game.playtime_mins = *mins;
                }
                game.cover = cover_for(root, &app_id);
                out.push(game);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_full_fake_steam_install() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("Steam");
        let lib2 = dir.path().join("SteamLibrary");
        fs::create_dir_all(root.join("steamapps")).unwrap();
        fs::create_dir_all(lib2.join("steamapps")).unwrap();
        fs::write(
            root.join("steamapps/libraryfolders.vdf"),
            format!("\"libraryfolders\" {{ \"0\" {{ \"path\" \"{}\" }} \"1\" {{ \"path\" \"{}\" }} }}", root.display(), lib2.display()).replace('\\', "\\\\"),
        )
        .unwrap();
        fs::write(lib2.join("steamapps/appmanifest_271590.acf"), "\"AppState\" { \"appid\" \"271590\" \"name\" \"Grand Theft Auto V\" \"installdir\" \"Grand Theft Auto V\" \"SizeOnDisk\" \"105000000000\" \"LastPlayed\" \"1700000000\" }").unwrap();
        fs::write(root.join("steamapps/appmanifest_228980.acf"), "\"AppState\" { \"appid\" \"228980\" \"name\" \"Steamworks Common Redistributables\" \"installdir\" \"x\" }").unwrap();
        fs::create_dir_all(root.join("userdata/123/config")).unwrap();
        fs::write(root.join("userdata/123/config/localconfig.vdf"), "\"UserLocalConfigStore\" { \"Software\" { \"Valve\" { \"Steam\" { \"apps\" { \"271590\" { \"LastPlayed\" \"1760000000\" \"Playtime\" \"5400\" } } } } } }").unwrap();
        fs::create_dir_all(root.join("appcache/librarycache/271590/abc")).unwrap();
        fs::write(root.join("appcache/librarycache/271590/abc/library_600x900.jpg"), b"jpg").unwrap();

        let games = games(&root);
        assert_eq!(games.len(), 1, "runtimes are skipped");
        let gta = &games[0];
        assert_eq!(gta.id, "steam:271590");
        assert_eq!(gta.size, 105_000_000_000);
        assert_eq!(gta.last_played, Some(1_760_000_000), "user config wins");
        assert_eq!(gta.playtime_mins, Some(5400));
        assert!(gta.cover.as_ref().unwrap().ends_with("abc/library_600x900.jpg"));
        assert!(gta.install_dir.starts_with(&lib2));
        assert_eq!(gta.launch, "steam://rungameid/271590");
    }
}
