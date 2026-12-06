//! The one place that decides what Wain Hub may move or delete.
//!
//! Every clean-up and every "send to Recycle Bin" goes through here, so a bug
//! in a rule or the UI can't reach Windows, programs or game files.

use crate::util::{depth_below_root, is_inside, path_key};
use std::path::{Path, PathBuf};

/// Folder names that are never touched, wherever they are.
const NEVER_NAMES: &[&str] = &[
    "game-storage", // FiveM: GTA V's own game files
    "system volume information",
    "$recycle.bin", // handled only by the Recycle Bin module
    "windowsapps",
    "winsxs",
    "system32",
    "syswow64",
];

/// Files Windows itself manages at the drive root.
const SYSTEM_FILES: &[&str] = &[
    "pagefile.sys",
    "hiberfil.sys",
    "swapfile.sys",
    "dumpstack.log.tmp",
    "bootmgr",
];

#[derive(Debug, Clone)]
pub struct Safety {
    /// Never touched, unless inside one of `allowed_inside`.
    protected: Vec<PathBuf>,
    /// Exceptions inside protected places (e.g. `C:\Windows\Temp`).
    /// Only cleanup rules may use these; picked files never can.
    allowed_inside: Vec<PathBuf>,
    /// Folders that may be emptied by rules but never removed as a whole
    /// (the user's home folder and its known folders).
    keep_folder_itself: Vec<PathBuf>,
}

impl Safety {
    pub fn new(
        protected: Vec<PathBuf>,
        allowed_inside: Vec<PathBuf>,
        keep_folder_itself: Vec<PathBuf>,
    ) -> Self {
        Safety {
            protected,
            allowed_inside,
            keep_folder_itself,
        }
    }

    /// The real Windows setup, built from environment variables.
    pub fn for_windows(var: impl Fn(&str) -> Option<String>) -> Self {
        let mut protected = Vec::new();
        let mut allowed = Vec::new();
        let mut keep = Vec::new();
        let system_drive = var("SystemDrive").unwrap_or_else(|| "C:".into());
        let windir = var("windir").unwrap_or_else(|| format!("{system_drive}\\Windows"));

        protected.push(PathBuf::from(&windir));
        for name in ["ProgramFiles", "ProgramFiles(x86)", "ProgramW6432", "ProgramData"] {
            if let Some(path) = var(name) {
                protected.push(PathBuf::from(path));
            }
        }
        protected.push(PathBuf::from(format!("{system_drive}\\Recovery")));
        protected.push(PathBuf::from(format!("{system_drive}\\Boot")));

        allowed.push(PathBuf::from(format!("{windir}\\Temp")));
        allowed.push(PathBuf::from(format!("{windir}\\SoftwareDistribution\\Download")));
        allowed.push(PathBuf::from(format!("{windir}\\Minidump")));
        allowed.push(PathBuf::from(format!("{windir}\\Prefetch\\ReadyBoot")));
        if let Some(program_data) = var("ProgramData") {
            allowed.push(PathBuf::from(format!(
                "{program_data}\\NVIDIA Corporation\\Downloader"
            )));
            allowed.push(PathBuf::from(format!(
                "{program_data}\\Microsoft\\Windows\\WER\\ReportArchive"
            )));
            allowed.push(PathBuf::from(format!(
                "{program_data}\\Microsoft\\Windows\\WER\\ReportQueue"
            )));
        }

        keep.push(PathBuf::from(format!("{system_drive}\\Users")));
        keep.push(PathBuf::from(format!("{system_drive}\\Users\\Public")));
        if let Some(profile) = var("USERPROFILE") {
            for sub in [
                "", "Desktop", "Documents", "Downloads", "Pictures", "Videos", "Music",
                "AppData", "AppData\\Local", "AppData\\Roaming", "OneDrive",
            ] {
                let path = if sub.is_empty() {
                    PathBuf::from(&profile)
                } else {
                    PathBuf::from(format!("{profile}\\{sub}"))
                };
                keep.push(path);
            }
        }
        Safety::new(protected, allowed, keep)
    }

    fn has_never_name(path: &Path) -> bool {
        let key = path_key(path);
        key.split('\\')
            .any(|segment| NEVER_NAMES.contains(&segment))
    }

    fn is_system_file(path: &Path) -> bool {
        let key = path_key(path);
        let name = key.rsplit('\\').next().unwrap_or_default();
        depth_below_root(path) == 1 && SYSTEM_FILES.contains(&name)
    }

    fn basic_checks(&self, path: &Path) -> Result<(), String> {
        if !path.is_absolute() && crate::util::drive_of(path).is_none() {
            return Err(format!("{} isn't a full path.", path.display()));
        }
        if depth_below_root(path) == 0 {
            return Err("Wain Hub never deletes a whole drive.".into());
        }
        if Self::has_never_name(path) {
            return Err(format!(
                "{} is protected (Windows or game files).",
                path.display()
            ));
        }
        if Self::is_system_file(path) {
            return Err(format!(
                "{} is managed by Windows. Change it in Windows settings instead.",
                path.display()
            ));
        }
        for protected in &self.protected {
            // Removing a folder that *contains* something protected is refused too.
            if is_inside(protected, path) {
                return Err(format!(
                    "{} holds Windows or program files, so Wain Hub won't remove it.",
                    path.display()
                ));
            }
        }
        for keep in &self.keep_folder_itself {
            if path_key(keep) == path_key(path) {
                return Err(format!(
                    "{} is one of your main folders. You can clear things inside it, not the folder itself.",
                    path.display()
                ));
            }
        }
        Ok(())
    }

    /// May a cleanup rule move this file or folder to the restore bin?
    pub fn check_clean(&self, path: &Path) -> Result<(), String> {
        self.basic_checks(path)?;
        for protected in &self.protected {
            if is_inside(path, protected) {
                let allowed = self
                    .allowed_inside
                    .iter()
                    .any(|allowed| is_inside(path, allowed) && path_key(path) != path_key(allowed));
                if !allowed {
                    return Err(format!(
                        "{} is inside a protected folder.",
                        path.display()
                    ));
                }
            }
        }
        Ok(())
    }

    /// May the user send this file or folder to the Recycle Bin from
    /// Space Finder (biggest files, duplicates, folders)?
    pub fn check_user_delete(&self, path: &Path) -> Result<(), String> {
        self.basic_checks(path)?;
        for protected in &self.protected {
            if is_inside(path, protected) {
                return Err(format!(
                    "{} is inside Windows or Program Files. Uninstall the program instead.",
                    path.display()
                ));
            }
        }
        Ok(())
    }

    /// Small summary for the UI's "Never touched" list.
    pub fn protected_paths(&self) -> Vec<String> {
        self.protected.iter().map(|p| p.display().to_string()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn windows_safety() -> Safety {
        Safety::for_windows(|name| {
            let value = match name {
                "SystemDrive" => "C:",
                "windir" => "C:\\Windows",
                "ProgramFiles" => "C:\\Program Files",
                "ProgramFiles(x86)" => "C:\\Program Files (x86)",
                "ProgramData" => "C:\\ProgramData",
                "USERPROFILE" => "C:\\Users\\Ray",
                _ => return None,
            };
            Some(value.to_string())
        })
    }

    #[test]
    fn rules_can_clean_caches_and_allowed_windows_folders() {
        let safety = windows_safety();
        assert!(safety
            .check_clean(Path::new("C:\\Users\\Ray\\AppData\\Local\\NVIDIA\\DXCache\\a.bin"))
            .is_ok());
        assert!(safety.check_clean(Path::new("C:\\Windows\\Temp\\setup.log")).is_ok());
        assert!(safety
            .check_clean(Path::new("C:\\Windows\\SoftwareDistribution\\Download\\abc"))
            .is_ok());
    }

    #[test]
    fn rules_cannot_touch_windows_or_programs() {
        let safety = windows_safety();
        assert!(safety.check_clean(Path::new("C:\\Windows\\System32\\x.dll")).is_err());
        assert!(safety.check_clean(Path::new("C:\\Windows\\explorer.exe")).is_err());
        assert!(safety.check_clean(Path::new("C:\\Program Files\\Steam\\a")).is_err());
        // The allowed folder itself can't be removed, only what's inside.
        assert!(safety.check_clean(Path::new("C:\\Windows\\Temp")).is_err());
        assert!(safety.check_clean(Path::new("c:/windows")).is_err());
    }

    #[test]
    fn fivem_game_storage_is_never_touched() {
        let safety = windows_safety();
        let game = "C:\\Users\\Ray\\AppData\\Local\\FiveM\\FiveM.app\\data\\game-storage\\ros_launcher.rpf";
        assert!(safety.check_clean(Path::new(game)).is_err());
        assert!(safety.check_user_delete(Path::new(game)).is_err());
        let cache = "C:\\Users\\Ray\\AppData\\Local\\FiveM\\FiveM.app\\data\\server-cache\\x";
        assert!(safety.check_clean(Path::new(cache)).is_ok());
    }

    #[test]
    fn drives_main_folders_and_system_files_are_refused() {
        let safety = windows_safety();
        assert!(safety.check_user_delete(Path::new("C:\\")).is_err());
        assert!(safety.check_user_delete(Path::new("D:\\")).is_err());
        assert!(safety.check_user_delete(Path::new("C:\\pagefile.sys")).is_err());
        assert!(safety.check_user_delete(Path::new("C:\\hiberfil.sys")).is_err());
        assert!(safety.check_user_delete(Path::new("C:\\Users\\Ray\\Downloads")).is_err());
        assert!(safety.check_user_delete(Path::new("C:\\Users\\Ray")).is_err());
        assert!(safety.check_user_delete(Path::new("C:\\Users")).is_err());
        // A folder that holds Windows can't be removed either.
        let safety_d = Safety::new(vec![PathBuf::from("D:\\Games\\Windows")], vec![], vec![]);
        assert!(safety_d.check_user_delete(Path::new("D:\\Games")).is_err());
        assert!(safety.check_clean(Path::new("C:\\$Recycle.Bin\\S-1-5\\$R1.txt")).is_err());
    }

    #[test]
    fn user_files_can_go_to_the_recycle_bin() {
        let safety = windows_safety();
        assert!(safety
            .check_user_delete(Path::new("C:\\Users\\Ray\\Downloads\\Win11.iso"))
            .is_ok());
        assert!(safety.check_user_delete(Path::new("D:\\Clips\\old.mp4")).is_ok());
        // Picked files can't use the rules' Windows exceptions.
        assert!(safety.check_user_delete(Path::new("C:\\Windows\\Temp\\a.tmp")).is_err());
    }

    #[test]
    fn relative_paths_are_refused() {
        let safety = windows_safety();
        assert!(safety.check_user_delete(Path::new("Downloads\\a.iso")).is_err());
    }
}
