//! `cargo run --release -p bpz-storage --example scan_speed -- C:\`
//! Prints how long a scan takes and what it found (used to check speed on the PC).
use bpz_storage::scan::{scan, ScanCounters, ScanOptions};
use std::sync::atomic::AtomicBool;

fn main() {
    let root = std::env::args().nth(1).unwrap_or_else(|| ".".into());
    let options = ScanOptions::new(&root);
    let result = scan(&options, &AtomicBool::new(false), &ScanCounters::default())
        .expect("scan failed");
    let gb = |b: u64| b as f64 / 1e9;
    println!(
        "{root}: {:.2} GB in {} files, {} folders, {} ms ({} locked folders, {} links skipped)",
        gb(result.stats.bytes),
        result.stats.files,
        result.stats.dirs,
        result.stats.elapsed_ms,
        result.stats.denied_dirs,
        result.stats.skipped_links
    );
    for file in result.top_files.iter().take(5) {
        println!("  {:>8.2} GB  {}", gb(file.size), file.path);
    }
    for category in result.categories.iter().take(5) {
        println!("  {:>8.2} GB  {}", gb(category.bytes), category.label);
    }
}
