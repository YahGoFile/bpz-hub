//! Epic Games library from the launcher's install manifests.

use super::{Game, Source};
use serde::Deserialize;
use std::fs;
use std::path::{Path, PathBuf};

pub const MANIFESTS: &str = "C:\\ProgramData\\Epic\\EpicGamesLauncher\\Data\\Manifests";

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Item {
    display_name: String,
    install_location: String,
    #[serde(default)]
    launch_executable: String,
    app_name: String,
    #[serde(default)]
    catalog_namespace: String,
    #[serde(default)]
    catalog_item_id: String,
    #[serde(default)]
    install_size: u64,
    #[serde(default, rename = "bIsIncompleteInstall")]
    b_is_incomplete_install: bool,
    #[serde(default)]
    app_categories: Vec<String>,
}

pub fn parse_item(text: &str) -> Option<Game> {
    let item: Item = serde_json::from_str(text).ok()?;
    let is_game = item.app_categories.is_empty() || item.app_categories.iter().any(|c| c == "games");
    if item.b_is_incomplete_install || item.launch_executable.is_empty() || !is_game {
        return None;
    }
    Some(Game {
        id: format!("epic:{}", item.app_name),
        source: Source::Epic,
        name: item.display_name,
        install_dir: PathBuf::from(&item.install_location),
        size: item.install_size,
        last_played: None,
        playtime_mins: None,
        cover: None,
        launch: format!(
            "com.epicgames.launcher://apps/{}%3A{}%3A{}?action=launch&silent=true",
            item.catalog_namespace, item.catalog_item_id, item.app_name
        ),
    })
}

pub fn games(manifests: &Path) -> Vec<Game> {
    let Ok(entries) = fs::read_dir(manifests) else { return Vec::new() };
    entries
        .flatten()
        .filter(|e| e.path().extension().is_some_and(|x| x.eq_ignore_ascii_case("item")))
        .filter_map(|e| fs::read_to_string(e.path()).ok())
        .filter_map(|t| parse_item(&t))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_installed_game_and_skips_others() {
        let good = r#"{"DisplayName":"Rocket League","InstallLocation":"D:\\Epic\\rocketleague","LaunchExecutable":"Binaries\\Win64\\RocketLeague.exe","AppName":"Sugar","CatalogNamespace":"9773aa1aa54f4f7b80e44bef04986cea","CatalogItemId":"530145df28a24424923f5828cc9031a1","InstallSize":28000000000,"AppCategories":["public","games","applications"]}"#;
        let g = parse_item(good).unwrap();
        assert_eq!(g.id, "epic:Sugar");
        assert_eq!(g.size, 28_000_000_000);
        assert!(g.launch.starts_with("com.epicgames.launcher://apps/9773"));
        let partial = good.replace("\"InstallSize\"", "\"bIsIncompleteInstall\":true,\"InstallSize\"");
        assert!(parse_item(&partial).is_none());
        let plugin = good.replace("[\"public\",\"games\",\"applications\"]", "[\"plugins\"]");
        assert!(parse_item(&plugin).is_none());
        assert!(parse_item("not json").is_none());
    }
}
