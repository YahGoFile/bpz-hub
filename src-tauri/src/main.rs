// No console window in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    // The admin helper: Wain Hub starts itself as admin for the few clean-ups
    // that need it, does just that job, and exits.
    let args: Vec<String> = std::env::args().collect();
    if let Some(code) = bpz_hub_lib::admin_helper::handle(&args) {
        std::process::exit(code);
    }
    bpz_hub_lib::run();
}
