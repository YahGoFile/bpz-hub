//! Puts the app installer (built first) inside the setup exe.
//! CI sets WAIN_PAYLOAD to the NSIS installer; without it the setup runs in demo mode.
use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-env-changed=WAIN_PAYLOAD");
    let out = PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR")).join("payload.bin");
    match std::env::var("WAIN_PAYLOAD") {
        Ok(path) if !path.is_empty() => {
            // A relative path means relative to the repo root (where CI runs),
            // not this crate's folder (where build scripts run).
            let mut full = PathBuf::from(&path);
            if full.is_relative() {
                full = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR")).join("..").join(full);
            }
            println!("cargo:rerun-if-changed={}", full.display());
            std::fs::copy(&full, &out).unwrap_or_else(|e| panic!("WAIN_PAYLOAD {}: {e}", full.display()));
        }
        _ => std::fs::write(&out, b"").expect("write empty payload"),
    }
    tauri_build::build()
}
