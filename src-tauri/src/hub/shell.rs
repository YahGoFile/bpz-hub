//! Desktop extras: tray icon, close to tray, start with Windows, the
//! crosshair/stats overlay window and global hotkeys.

use super::{HubResult, HubState};
use bpz_core::{cmd, HubError};
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

const RUN_KEY: &str = "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const RUN_NAME: &str = "Wain Hub";
pub const MINIMIZED_FLAG: &str = "--minimized";

pub fn show_main(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
    }
}

/// Tray menu actions are handled by the main window (it owns the UI state).
fn action(app: &AppHandle, what: &str) {
    let _ = app.emit_to("main", "tray-action", what.to_string());
}

#[cfg_attr(not(windows), allow(dead_code))]
pub fn tray(app: &AppHandle) -> tauri::Result<()> {
    let open = MenuItem::with_id(app, "open", "Open Wain Hub", true, None::<&str>)?;
    let join = MenuItem::with_id(app, "join", "Join my server", true, None::<&str>)?;
    let race = MenuItem::with_id(app, "race", "Get race-ready", true, None::<&str>)?;
    let crosshair = MenuItem::with_id(app, "crosshair", "Crosshair on/off   Ctrl+Shift+X", true, None::<&str>)?;
    let next = MenuItem::with_id(app, "crosshair-next", "Next crosshair   Ctrl+Alt+X", true, None::<&str>)?;
    let stream = MenuItem::with_id(app, "stream", "Stream mode on/off", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit Wain Hub", true, None::<&str>)?;
    let sep = PredefinedMenuItem::separator(app)?;
    let sep2 = PredefinedMenuItem::separator(app)?;
    let menu = Menu::with_items(app, &[&open, &sep, &join, &race, &crosshair, &next, &stream, &sep2, &quit])?;
    let mut builder = TrayIconBuilder::with_id("main").tooltip("Wain Hub").menu(&menu).show_menu_on_left_click(false);
    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    builder
        .on_menu_event(|app, event| match event.id().as_ref() {
            "open" => show_main(app),
            "quit" => app.exit(0),
            "race" => {
                show_main(app);
                action(app, "race");
            }
            other => action(app, other),
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = event {
                show_main(tray.app_handle());
            }
        })
        .build(app)?;
    Ok(())
}

/// In-game hotkeys: Ctrl+Shift+X turns the crosshair on/off,
/// Ctrl+Alt+X switches to the next saved crosshair.
pub fn hotkeys(app: &AppHandle) {
    let keys = [
        (Shortcut::new(Some(Modifiers::CONTROL | Modifiers::SHIFT), Code::KeyX), "crosshair"),
        (Shortcut::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::KeyX), "crosshair-next"),
    ];
    for (key, what) in keys {
        let _ = app.global_shortcut().on_shortcut(key, move |app, _shortcut, event| {
            if event.state() == ShortcutState::Pressed {
                action(app, what);
            }
        });
    }
}

/// Should the close button hide to the tray instead of quitting?
pub fn close_to_tray(app: &AppHandle) -> bool {
    app.tray_by_id("main").is_some() && app.try_state::<HubState>().map(|s| s.settings().close_to_tray).unwrap_or(true)
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Autostart {
    pub enabled: bool,
}

#[tauri::command(async)]
pub fn app_autostart() -> Autostart {
    let enabled = bpz_core::reg::value(RUN_KEY, RUN_NAME).is_some();
    Autostart { enabled }
}

/// Start with Windows, quietly in the tray.
#[tauri::command(async)]
pub fn app_set_autostart(enabled: bool) -> HubResult<()> {
    if enabled {
        let exe = std::env::current_exe().map_err(|e| HubError::msg(e.to_string()))?;
        let value = format!("\"{}\" {MINIMIZED_FLAG}", exe.display());
        cmd::run("reg", &["add", RUN_KEY, "/v", RUN_NAME, "/t", "REG_SZ", "/d", &value, "/f"]).map(|_| ())
    } else {
        let _ = cmd::run("reg", &["delete", RUN_KEY, "/v", RUN_NAME, "/f"]);
        Ok(())
    }
}

/// Shows or hides the click-through overlay (crosshair and/or stats corner).
#[tauri::command(async)]
pub fn overlay_show(visible: bool, app: AppHandle) -> HubResult<()> {
    let existing = app.get_webview_window("overlay");
    if !visible {
        if let Some(w) = existing {
            let _ = w.hide();
        }
        return Ok(());
    }
    let window = match existing {
        Some(w) => w,
        None => {
            let monitor = app
                .get_webview_window("main")
                .and_then(|m| m.primary_monitor().ok().flatten())
                .ok_or_else(|| HubError::msg("Couldn't find your screen."))?;
            let size = monitor.size().to_logical::<f64>(monitor.scale_factor());
            let pos = monitor.position().to_logical::<f64>(monitor.scale_factor());
            WebviewWindowBuilder::new(&app, "overlay", WebviewUrl::App("index.html#overlay".into()))
                .title("Wain Hub overlay")
                .transparent(true)
                .decorations(false)
                .shadow(false)
                .always_on_top(true)
                .skip_taskbar(true)
                .resizable(false)
                .focused(false)
                .inner_size(size.width, size.height)
                .position(pos.x, pos.y)
                .build()
                .map_err(|e| HubError::msg(format!("Couldn't open the overlay: {e}")))?
        }
    };
    window.set_ignore_cursor_events(true).map_err(|e| HubError::msg(e.to_string()))?;
    let _ = window.show();
    Ok(())
}

#[tauri::command]
pub fn app_quit(app: AppHandle) {
    app.exit(0);
}
