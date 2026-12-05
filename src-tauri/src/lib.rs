//! BPZ Hub app. Each feature is a folder with its own commands; this file
//! only wires them up.

pub mod admin_helper;
mod paths;
mod space_finder;

use tauri::Manager;

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(space_finder::SpaceFinderState::default())
        .setup(|app| {
            let paths = paths::AppPaths::resolve(app.handle())?;
            space_finder::purge_old_restore_bins(&paths);
            app.manage(paths);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            space_finder::commands::sf_status,
            space_finder::commands::sf_drives,
            space_finder::commands::sf_scan,
            space_finder::commands::sf_cancel_scan,
            space_finder::commands::sf_folder,
            space_finder::commands::sf_locate,
            space_finder::commands::sf_quick_wins,
            space_finder::commands::sf_clean,
            space_finder::commands::sf_restore_batches,
            space_finder::commands::sf_restore_bin_list,
            space_finder::commands::sf_recycle_list,
            space_finder::commands::sf_recycle_restore,
            space_finder::commands::sf_recycle_delete,
            space_finder::commands::sf_recycle_empty,
            space_finder::commands::sf_find_duplicates,
            space_finder::commands::sf_cancel_duplicates,
            space_finder::commands::sf_trash,
            space_finder::commands::sf_trash_duplicates,
            space_finder::commands::sf_reveal,
            space_finder::commands::sf_history,
            space_finder::commands::sf_open_disk_cleanup,
        ])
        .run(tauri::generate_context!())
        .expect("BPZ Hub failed to start");
}
