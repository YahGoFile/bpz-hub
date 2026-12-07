// Wain Hub Setup: a branded installer window. No console window on Windows.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod setup;

use serde::Serialize;
use std::time::Duration;
use tauri::ipc::Channel;

/// The app installer, built first and packed into this exe (empty = demo mode).
static PAYLOAD: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/payload.bin"));

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Info {
    version: String,
    demo: bool,
    payload_mb: f64,
    installed: Option<String>,
    old: Vec<String>,
    running: Vec<String>,
}

#[tauri::command]
async fn setup_info() -> Info {
    tauri::async_runtime::spawn_blocking(|| Info {
        version: env!("CARGO_PKG_VERSION").into(),
        demo: PAYLOAD.is_empty(),
        payload_mb: PAYLOAD.len() as f64 / 1e6,
        installed: setup::find(setup::APP_NAME).map(|i| i.version.unwrap_or_else(|| "installed".into())),
        old: setup::OLD_NAMES.iter().filter(|n| setup::find(n).is_some()).map(|n| n.to_string()).collect(),
        running: setup::app_processes(),
    })
    .await
    .unwrap_or(Info { version: "?".into(), demo: true, payload_mb: 0.0, installed: None, old: vec![], running: vec![] })
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct Step {
    id: String,
    /// "run", "done", "skip", "fail"
    status: String,
    detail: String,
}

fn send(ch: &Channel<Step>, id: &str, status: &str, detail: impl Into<String>) {
    let _ = ch.send(Step { id: id.into(), status: status.into(), detail: detail.into() });
}

/// Does the whole install, reporting each step. Returns the app's exe path.
#[tauri::command]
async fn setup_install(options: setup::Options, on_step: Channel<Step>) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || run_install(&options, &on_step)).await.map_err(|e| e.to_string())?
}

fn run_install(options: &setup::Options, ch: &Channel<Step>) -> Result<String, String> {
    if PAYLOAD.is_empty() {
        // Demo (no app packed in): walk through the screens.
        for id in ["close", "old", "app", "shortcuts", "finish"] {
            send(ch, id, "run", "");
            std::thread::sleep(Duration::from_millis(700));
            send(ch, id, "done", "");
        }
        return Ok(String::new());
    }

    send(ch, "close", "run", "");
    let running = setup::app_processes();
    if running.is_empty() {
        send(ch, "close", "skip", "Nothing open");
    } else {
        setup::close_apps();
        send(ch, "close", "done", running.join(", "));
    }

    send(ch, "old", "run", "");
    let mut removed = Vec::new();
    if options.remove_old {
        for name in setup::OLD_NAMES {
            if let Some(entry) = setup::find(name) {
                match setup::uninstall_quietly(&entry) {
                    Ok(()) => removed.push(name.to_string()),
                    Err(e) => send(ch, "old", "run", format!("{name}: {e}")),
                }
            }
        }
    }
    send(ch, "old", if removed.is_empty() { "skip" } else { "done" }, if removed.is_empty() { "Nothing to remove".to_string() } else { format!("Removed {} (your settings stay)", removed.join(", ")) });

    send(ch, "app", "run", "");
    if let Err(e) = setup::run_payload(PAYLOAD, &std::env::temp_dir()) {
        send(ch, "app", "fail", e.to_string());
        return Err(e.to_string());
    }
    let exe = setup::find(setup::APP_NAME).and_then(|i| i.exe).filter(|p| p.is_file()).or_else(setup::default_exe);
    let Some(exe) = exe else {
        let msg = "Installed, but Windows didn't say where. Find Wain Hub in the Start menu.".to_string();
        send(ch, "app", "fail", &msg);
        return Err(msg);
    };
    send(ch, "app", "done", exe.display().to_string());

    send(ch, "shortcuts", "run", "");
    let mut notes = Vec::new();
    if let Err(e) = setup::set_desktop_shortcut(&exe, options.desktop_shortcut) {
        notes.push(e.to_string());
    }
    if let Err(e) = setup::set_autostart(&exe, options.start_with_windows) {
        notes.push(e.to_string());
    }
    send(ch, "shortcuts", "done", notes.join(" "));
    send(ch, "finish", "done", "");
    Ok(exe.display().to_string())
}

#[tauri::command]
fn setup_launch(exe: String) -> Result<(), String> {
    if exe.is_empty() {
        return Ok(());
    }
    bpz_core::process::open(&exe).map_err(|e| e.to_string())
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![setup_info, setup_install, setup_launch])
        .run(tauri::generate_context!())
        .expect("Wain Hub Setup failed to start");
}
