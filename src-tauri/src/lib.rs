//! Wain Hub app. Each feature is a folder with its own commands; this file
//! only wires them up.

pub mod admin_helper;
mod hub;
mod paths;
mod space_finder;
mod system;

use tauri::Manager;

pub fn run() {
    tauri::Builder::default()
        // A second start just brings the open window to the front.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| hub::shell::show_main(app)))
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .manage(space_finder::SpaceFinderState::default())
        .manage(system::SystemState::default())
        .setup(|app| {
            let paths = paths::AppPaths::resolve(app.handle())?;
            space_finder::purge_old_restore_bins(&paths);
            app.manage(hub::HubState::new(paths.data.clone()));
            app.manage(paths);
            hub::watcher::start(app.handle().clone());
            // The tray is a Windows feature (on Linux it needs extra system
            // libraries and panics without them). No tray = the close button really closes.
            #[cfg(windows)]
            if let Err(e) = hub::shell::tray(app.handle()) {
                eprintln!("tray icon unavailable: {e}");
            }
            hub::shell::hotkeys(app.handle());
            // Started with Windows: stay in the tray. Otherwise show the window.
            let minimized = std::env::args().any(|a| a == hub::shell::MINIMIZED_FLAG);
            if !minimized {
                hub::shell::show_main(app.handle());
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                if window.label() == "main" && hub::shell::close_to_tray(window.app_handle()) {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            system::sys_snapshot,
            hub::hub_settings,
            hub::shell::app_autostart,
            hub::shell::app_set_autostart,
            hub::shell::overlay_show,
            hub::shell::app_quit,
            hub::shell::games_running,
            hub::shell::app_backup,
            hub::shell::app_restore,
            hub::apps::apps_catalog,
            hub::apps::apps_search,
            hub::apps::apps_installed,
            hub::apps::apps_updates,
            hub::apps::apps_run,
            hub::apps::apps_install_file,
            hub::optimize::opt_tweaks,
            hub::optimize::opt_tweak_set,
            hub::net::net_dns,
            hub::net::net_dns_bench,
            hub::net::net_dns_set,
            hub::fivem::fivem_heatmap,
            hub::fivem::fivem_badges,
            hub::fivem::fivem_backups,
            hub::fivem::fivem_backup_now,
            hub::fivem::fivem_backup_restore,
            hub::games::games_wrap,
            hub::games::games_save_png,
            hub::hub_save_settings,
            hub::games::games_list,
            hub::games::games_cover,
            hub::games::games_launch,
            hub::games::games_open_folder,
            hub::games::games_add,
            hub::games::games_remove,
            hub::games::games_pick,
            hub::games::games_set_profile,
            hub::games::games_active,
            hub::race::race_check,
            hub::race::race_go,
            hub::race::race_undo,
            hub::fivem::fivem_overview,
            hub::fivem::fivem_refresh,
            hub::fivem::fivem_set_server,
            hub::fivem::fivem_lookup,
            hub::fivem::fivem_pin,
            hub::fivem::fivem_forget_server,
            hub::fivem::fivem_slot_watch,
            hub::fivem::fivem_play,
            hub::fps::fps_games,
            hub::fps::fps_apply,
            hub::fps::fps_restore,
            hub::fps::fps_boost_play,
            hub::fps::fps_set_boost,
            hub::fivem::fivem_servers,
            hub::fivem::fivem_gta_keep,
            hub::fivem::fivem_slot_watching,
            hub::fivem::fivem_join,
            hub::fivem::fivem_launch,
            hub::fivem::fivem_mods,
            hub::fivem::fivem_mod_toggle,
            hub::fivem::fivem_mod_set_save,
            hub::fivem::fivem_mod_set_delete,
            hub::fivem::fivem_mod_set_apply,
            hub::fivem::fivem_mods_restore,
            hub::fivem::fivem_crashes,
            hub::fivem::fivem_fix_plan,
            hub::fivem::fivem_fix_close,
            hub::fivem::fivem_gta,
            hub::fivem::fivem_gta_apply,
            hub::fivem::fivem_gta_restore,
            hub::stats::stats_snapshot,
            hub::stats::stats_history,
            hub::stats::stats_bottleneck,
            hub::stats::stats_gpu_cards,
            hub::stats::stats_end_process,
            hub::net::net_connection,
            hub::net::net_speed_test,
            hub::net::net_cancel_speed,
            hub::net::net_speed_history,
            hub::net::net_pings,
            hub::net::net_set_targets,
            hub::net::net_trace,
            hub::audio::audio_devices,
            hub::audio::audio_set_device_volume,
            hub::audio::audio_set_device_mute,
            hub::audio::audio_apps,
            hub::audio::audio_set_app_volume,
            hub::audio::audio_set_app_mute,
            hub::audio::audio_mic_status,
            hub::audio::audio_mic_apply,
            hub::audio::audio_open,
            hub::optimize::opt_startup_list,
            hub::optimize::opt_startup_set,
            hub::optimize::opt_power_plans,
            hub::optimize::opt_power_set,
            hub::optimize::opt_power_add_ultimate,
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
        .expect("Wain Hub failed to start");
}
