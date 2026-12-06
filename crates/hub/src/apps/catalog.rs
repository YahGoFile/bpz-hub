//! Hand-picked apps and bundles. Every id was checked against the winget
//! catalogue (microsoft/winget-pkgs) on 2026-12-06.

use serde::Serialize;

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogApp {
    pub id: &'static str,
    pub name: &'static str,
    pub category: &'static str,
    pub blurb: &'static str,
}

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Bundle {
    pub id: &'static str,
    pub name: &'static str,
    pub blurb: &'static str,
    pub apps: &'static [&'static str],
}

const fn app(id: &'static str, name: &'static str, category: &'static str, blurb: &'static str) -> CatalogApp {
    CatalogApp { id, name, category, blurb }
}

pub const APPS: &[CatalogApp] = &[
    app("Valve.Steam", "Steam", "Game launchers", "The big one."),
    app("EpicGames.EpicGamesLauncher", "Epic Games", "Game launchers", "Fortnite, Rocket League and free weekly games."),
    app("RockstarGames.Launcher", "Rockstar Games Launcher", "Game launchers", "Needed for GTA V and FiveM."),
    app("Cfx.re.FiveM", "FiveM", "Game launchers", "GTA V roleplay servers like Metro Networks."),
    app("ElectronicArts.EADesktop", "EA app", "Game launchers", "EA and Origin games."),
    app("Ubisoft.Connect", "Ubisoft Connect", "Game launchers", "Ubisoft games."),
    app("Blizzard.BattleNet", "Battle.net", "Game launchers", "Blizzard and Call of Duty."),
    app("GOG.Galaxy", "GOG Galaxy", "Game launchers", "DRM-free games, all launchers in one."),
    app("Nvidia.GeForceNow", "GeForce NOW", "Game launchers", "Cloud gaming."),
    app("Discord.Discord", "Discord", "Chat", "Voice and text with your crew."),
    app("TeamSpeakSystems.TeamSpeakClient", "TeamSpeak", "Chat", "Low-latency voice, used by some RP servers."),
    app("Telegram.TelegramDesktop", "Telegram", "Chat", "Messaging."),
    app("Microsoft.Teams", "Microsoft Teams", "Chat", "Work and school calls."),
    app("OBSProject.OBSStudio", "OBS Studio", "Stream and record", "Streaming and recording, free."),
    app("Streamlabs.Streamlabs", "Streamlabs", "Stream and record", "OBS with alerts and overlays built in."),
    app("MedalB.V.Medal", "Medal", "Stream and record", "Clip your best moments."),
    app("ShareX.ShareX", "ShareX", "Stream and record", "Screenshots and quick screen recordings."),
    app("Elgato.StreamDeck", "Stream Deck", "Stream and record", "For Elgato Stream Deck owners."),
    app("Spotify.Spotify", "Spotify", "Music and video", "Music."),
    app("VideoLAN.VLC", "VLC", "Music and video", "Plays any video file."),
    app("VB-Audio.Voicemeeter", "Voicemeeter", "Audio", "Mix mic and audio sources."),
    app("VB-Audio.Voicemeeter.Banana", "Voicemeeter Banana", "Audio", "Voicemeeter with more inputs."),
    app("Google.Chrome", "Chrome", "Browsers", "Google's browser."),
    app("Mozilla.Firefox", "Firefox", "Browsers", "Private and light."),
    app("Brave.Brave", "Brave", "Browsers", "Blocks ads built in."),
    app("Opera.OperaGX", "Opera GX", "Browsers", "The gaming browser, with RAM and CPU limits."),
    app("Guru3D.Afterburner", "MSI Afterburner", "PC tools", "GPU overclocking, fan curves and the FPS overlay."),
    app("REALiX.HWiNFO", "HWiNFO", "PC tools", "Every sensor in your PC."),
    app("CPUID.CPU-Z", "CPU-Z", "PC tools", "What's inside your PC."),
    app("TechPowerUp.GPU-Z", "GPU-Z", "PC tools", "Graphics card details."),
    app("Logitech.GHUB", "Logitech G HUB", "PC tools", "Logitech mice, keyboards and headsets."),
    app("Corsair.iCUE.5", "Corsair iCUE", "PC tools", "Corsair RGB and fans."),
    app("Microsoft.PowerToys", "PowerToys", "PC tools", "Handy extras from Microsoft."),
    app("voidtools.Everything", "Everything", "PC tools", "Finds any file instantly."),
    app("7zip.7zip", "7-Zip", "PC tools", "Opens .zip, .rar and .7z."),
    app("Rufus.Rufus", "Rufus", "PC tools", "Make bootable USB drives."),
    app("Notepad++.Notepad++", "Notepad++", "PC tools", "Better Notepad, great for server configs."),
    app("Microsoft.VisualStudioCode", "VS Code", "PC tools", "Code editor."),
    app("AnyDesk.AnyDesk", "AnyDesk", "PC tools", "Remote help from a mate."),
    app("Parsec.Parsec", "Parsec", "PC tools", "Play together remotely, low latency."),
    app("qBittorrent.qBittorrent", "qBittorrent", "PC tools", "Torrent client without ads."),
    app("Malwarebytes.Malwarebytes", "Malwarebytes", "Security", "Second-opinion malware scan."),
    app("Proton.ProtonVPN", "Proton VPN", "Security", "VPN with a free plan."),
    app("Overwolf.CurseForge", "CurseForge", "Game launchers", "Mods for Minecraft and more."),
    app("Microsoft.VCRedist.2015+.x64", "Visual C++ Redistributable", "Game essentials", "Many games won't start without it."),
    app("Microsoft.DirectX", "DirectX End-User Runtime", "Game essentials", "Older DirectX files GTA V and others need."),
    app("Microsoft.DotNet.DesktopRuntime.8", ".NET Desktop Runtime 8", "Game essentials", "Needed by many tools and launchers."),
];

pub const BUNDLES: &[Bundle] = &[
    Bundle {
        id: "fivem-ready",
        name: "FiveM ready",
        blurb: "Everything to get on Metro: Rockstar launcher, FiveM, Discord and the runtimes GTA needs.",
        apps: &["Microsoft.VCRedist.2015+.x64", "Microsoft.DirectX", "RockstarGames.Launcher", "Cfx.re.FiveM", "Discord.Discord"],
    },
    Bundle {
        id: "new-pc",
        name: "New gaming PC",
        blurb: "Steam, Epic, Discord, a browser, 7-Zip, VLC and the game runtimes.",
        apps: &["Microsoft.VCRedist.2015+.x64", "Microsoft.DirectX", "Valve.Steam", "EpicGames.EpicGamesLauncher", "Discord.Discord", "Google.Chrome", "7zip.7zip", "VideoLAN.VLC"],
    },
    Bundle {
        id: "streamer",
        name: "Streamer kit",
        blurb: "OBS, Medal for clips, Voicemeeter, Spotify and ShareX.",
        apps: &["OBSProject.OBSStudio", "MedalB.V.Medal", "VB-Audio.Voicemeeter", "Spotify.Spotify", "ShareX.ShareX"],
    },
    Bundle {
        id: "tuner",
        name: "PC tuner",
        blurb: "MSI Afterburner, HWiNFO, CPU-Z and GPU-Z.",
        apps: &["Guru3D.Afterburner", "REALiX.HWiNFO", "CPUID.CPU-Z", "TechPowerUp.GPU-Z"],
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundles_only_use_catalog_apps_and_ids_are_unique() {
        for b in BUNDLES {
            for id in b.apps {
                assert!(APPS.iter().any(|a| a.id == *id), "{id} in {} isn't in the catalog", b.name);
            }
        }
        let mut ids: Vec<&str> = APPS.iter().map(|a| a.id).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), APPS.len());
        assert!(APPS.iter().all(|a| super::super::winget::valid_id(a.id)));
    }
}
