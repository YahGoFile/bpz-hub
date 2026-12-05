//! BPZ Hub app. Each feature is a folder with its own commands; this file
//! only wires them up.

pub mod admin_helper;
mod paths;
mod space_finder;
mod system;

use tauri::Manager;

pub fn run() {
    tauri::Builder::default()
        // A second start just brings the open window to the front.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.unminimize();
                let _ = window.show();
                let _ = window.set_focus();
            }
        }))
        .plugin(tauri_plugin_opener::init())
        .manage(space_finder::SpaceFinderState::default())
        .manage(system::SystemState::default())
        .setup(|app| {
            let paths = paths::AppPaths::resolve(app.handle())?;
            space_finder::purge_old_restore_bins(&paths);
            app.manage(paths);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            system::sys_snapshot,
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
