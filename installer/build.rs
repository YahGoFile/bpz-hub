//! Puts the app installer (built first) inside the setup exe.
//! CI sets WAIN_PAYLOAD to the NSIS installer; without it the setup runs in demo mode.
use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-env-changed=WAIN_PAYLOAD");
    let out = PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR")).join("payload.bin");
    match std::env::var("WAIN_PAYLOAD") {
        Ok(path) if !path.is_empty() => {
            println!("cargo:rerun-if-changed={path}");
            std::fs::copy(&path, &out).unwrap_or_else(|e| panic!("WAIN_PAYLOAD {path}: {e}"));
        }
        _ => std::fs::write(&out, b"").expect("write empty payload"),
    }
    tauri_build::build()
}
