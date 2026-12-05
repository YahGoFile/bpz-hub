//! Parallel folder scanner.
//!
//! Walks a drive or folder once and builds:
//! - a size tree of folders (small folders are folded away to keep memory low),
//! - the biggest files on the drive, and big files nobody has touched in a year,
//! - totals per file type and per extension.
//!
//! Links and junctions are skipped (no double counting, no loops). Online-only
//! OneDrive files don't count, because they don't use disk space.

use crate::category::Category;
use crate::error::StorageError;
use crate::util::{extension_of, unix_secs};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::cmp::{Ordering as CmpOrdering, Reverse};
use std::collections::{BinaryHeap, HashMap};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::{Instant, SystemTime};

const MB: u64 = 1024 * 1024;

#[derive(Debug, Clone)]
pub struct ScanOptions {
    pub root: PathBuf,
    /// Worker threads. Use few on spinning hard drives.
    pub threads: usize,
    /// Files at least this big are listed on their folder (shown in the map).
    pub big_file_threshold: u64,
    /// How many of the drive's biggest files to keep.
    pub top_files_limit: usize,
    /// "Old" means not changed for this many days.
    pub old_file_days: u64,
    /// Only files at least this big count as old space-wasters.
    pub old_file_min_size: u64,
    /// Folders keep at most this many sub-folders; the smallest are folded.
    pub keep_children_max: usize,
    /// The biggest few sub-folders are always kept, however small.
    pub keep_children_min: usize,
}

impl ScanOptions {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        let threads = std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(4)
            .min(8);
        ScanOptions {
            root: root.into(),
            threads,
            big_file_threshold: 64 * MB,
            top_files_limit: 500,
            old_file_days: 365,
            old_file_min_size: 100 * MB,
            keep_children_max: 300,
            keep_children_min: 12,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileEntry {
    pub path: String,
    pub size: u64,
    /// Last changed, seconds since 1970.
    pub modified: Option<i64>,
    pub category: Category,
}

#[derive(Debug, Clone, Default)]
pub struct DirNode {
    pub name: String,
    /// Everything inside, including sub-folders.
    pub size: u64,
    pub files: u64,
    pub dirs: u64,
    /// Just the files sitting directly in this folder.
    pub own_size: u64,
    pub own_files: u64,
    /// Newest change anywhere inside (seconds since 1970).
    pub newest: Option<i64>,
    /// Windows wouldn't let us look inside (needs admin).
    pub denied: bool,
    /// Biggest sub-folders first. Small ones are folded into `folded_*`.
    pub children: Vec<DirNode>,
    pub folded_size: u64,
    pub folded_count: u64,
    /// Big files directly in this folder, biggest first.
    pub big_files: Vec<FileEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CategoryStat {
    pub category: Category,
    pub label: String,
    pub bytes: u64,
    pub files: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExtensionStat {
    pub extension: String,
    pub bytes: u64,
    pub files: u64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanStats {
    pub files: u64,
    pub dirs: u64,
    pub bytes: u64,
    pub denied_dirs: u64,
    /// A few folders we couldn't open, so the UI can name them.
    pub denied_examples: Vec<String>,
    pub skipped_links: u64,
    /// OneDrive files that are online-only (not using disk space).
    pub cloud_only_bytes: u64,
    pub elapsed_ms: u64,
}

#[derive(Debug, Clone)]
pub struct ScanResult {
    pub root_path: String,
    pub root: DirNode,
    pub top_files: Vec<FileEntry>,
    pub old_files: Vec<FileEntry>,
    pub categories: Vec<CategoryStat>,
    pub extensions: Vec<ExtensionStat>,
    pub stats: ScanStats,
    pub finished_at: i64,
}

/// Live numbers the UI polls while a scan runs.
#[derive(Debug, Default)]
pub struct ScanCounters {
    pub files: AtomicU64,
    pub dirs: AtomicU64,
    pub bytes: AtomicU64,
    pub denied: AtomicU64,
    current: Mutex<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanProgress {
    pub files: u64,
    pub dirs: u64,
    pub bytes: u64,
    pub denied: u64,
    pub current: String,
}

impl ScanCounters {
    pub fn snapshot(&self) -> ScanProgress {
        ScanProgress {
            files: self.files.load(Ordering::Relaxed),
            dirs: self.dirs.load(Ordering::Relaxed),
            bytes: self.bytes.load(Ordering::Relaxed),
            denied: self.denied.load(Ordering::Relaxed),
            current: self.current.lock().map(|c| c.clone()).unwrap_or_default(),
        }
    }

    fn set_current(&self, path: &Path) {
        // Never wait on this lock: progress text is nice-to-have.
        if let Ok(mut current) = self.current.try_lock() {
            *current = path.display().to_string();
        }
    }
}

// ---------------------------------------------------------------------------
// Keeping the N biggest files without sorting millions of them.

#[derive(Debug, Clone, PartialEq, Eq)]
struct Ranked {
    size: u64,
    path: String,
    modified: Option<i64>,
    category: Category,
}

impl Ord for Ranked {
    fn cmp(&self, other: &Self) -> CmpOrdering {
        self.size
            .cmp(&other.size)
            .then_with(|| other.path.cmp(&self.path))
    }
}
impl PartialOrd for Ranked {
    fn partial_cmp(&self, other: &Self) -> Option<CmpOrdering> {
        Some(self.cmp(other))
    }
}

struct TopFiles {
    limit: usize,
    heap: Mutex<BinaryHeap<Reverse<Ranked>>>,
    /// Smallest size still in the list once it's full (quick reject).
    floor: AtomicU64,
}

impl TopFiles {
    fn new(limit: usize) -> Self {
        TopFiles {
            limit,
            heap: Mutex::new(BinaryHeap::with_capacity(limit + 1)),
            floor: AtomicU64::new(0),
        }
    }

    fn offer(&self, item: Ranked) {
        if self.limit == 0 || item.size <= self.floor.load(Ordering::Relaxed) {
            return;
        }
        let Ok(mut heap) = self.heap.lock() else {
            return;
        };
        heap.push(Reverse(item));
        if heap.len() > self.limit {
            heap.pop();
        }
        if heap.len() == self.limit {
            if let Some(Reverse(smallest)) = heap.peek() {
                self.floor.store(smallest.size, Ordering::Relaxed);
            }
        }
    }

    fn into_sorted(self) -> Vec<FileEntry> {
        let heap = self.heap.into_inner().unwrap_or_default();
        let mut items: Vec<Ranked> = heap.into_iter().map(|Reverse(r)| r).collect();
        items.sort_by(|a, b| b.cmp(a));
        items
            .into_iter()
            .map(|r| FileEntry {
                path: r.path,
                size: r.size,
                modified: r.modified,
                category: r.category,
            })
            .collect()
    }
}

// ---------------------------------------------------------------------------

struct Context<'a> {
    options: &'a ScanOptions,
    cancel: &'a AtomicBool,
    counters: &'a ScanCounters,
    top: TopFiles,
    old: TopFiles,
    old_before: i64,
    categories: Mutex<HashMap<Category, (u64, u64)>>,
    extensions: Mutex<HashMap<String, (u64, u64)>>,
    denied_examples: Mutex<Vec<String>>,
    skipped_links: AtomicU64,
    cloud_only: AtomicU64,
}

impl Context<'_> {
    fn cancelled(&self) -> bool {
        self.cancel.load(Ordering::Relaxed)
    }

    fn note_denied(&self, path: &Path) {
        self.counters.denied.fetch_add(1, Ordering::Relaxed);
        if let Ok(mut examples) = self.denied_examples.lock() {
            if examples.len() < 8 {
                examples.push(path.display().to_string());
            }
        }
    }
}

/// Folder-local tallies, merged into the shared ones once per folder.
#[derive(Default)]
struct LocalTally {
    categories: HashMap<Category, (u64, u64)>,
    extensions: HashMap<String, (u64, u64)>,
}

impl LocalTally {
    fn add(&mut self, extension: Option<String>, category: Category, size: u64) {
        let slot = self.categories.entry(category).or_default();
        slot.0 += size;
        slot.1 += 1;
        if let Some(ext) = extension {
            let slot = self.extensions.entry(ext).or_default();
            slot.0 += size;
            slot.1 += 1;
        }
    }

    fn merge_into(self, ctx: &Context) {
        if let Ok(mut shared) = ctx.categories.lock() {
            for (key, (bytes, files)) in self.categories {
                let slot = shared.entry(key).or_default();
                slot.0 += bytes;
                slot.1 += files;
            }
        }
        if let Ok(mut shared) = ctx.extensions.lock() {
            for (key, (bytes, files)) in self.extensions {
                let slot = shared.entry(key).or_default();
                slot.0 += bytes;
                slot.1 += files;
            }
        }
    }
}

#[cfg(windows)]
fn is_cloud_only(metadata: &fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    const FILE_ATTRIBUTE_OFFLINE: u32 = 0x0000_1000;
    const FILE_ATTRIBUTE_RECALL_ON_OPEN: u32 = 0x0004_0000;
    const FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS: u32 = 0x0040_0000;
    metadata.file_attributes()
        & (FILE_ATTRIBUTE_OFFLINE | FILE_ATTRIBUTE_RECALL_ON_OPEN | FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS)
        != 0
}

#[cfg(not(windows))]
fn is_cloud_only(_metadata: &fs::Metadata) -> bool {
    false
}

fn scan_dir(path: &Path, name: String, ctx: &Context) -> DirNode {
    let mut node = DirNode {
        name,
        ..DirNode::default()
    };
    if ctx.cancelled() {
        return node;
    }

    let entries = match fs::read_dir(path) {
        Ok(entries) => entries,
        Err(error) => {
            if error.kind() == std::io::ErrorKind::PermissionDenied {
                node.denied = true;
                ctx.note_denied(path);
            }
            return node;
        }
    };

    ctx.counters.dirs.fetch_add(1, Ordering::Relaxed);
    ctx.counters.set_current(path);

    let mut sub_dirs: Vec<(PathBuf, String)> = Vec::new();
    let mut tally = LocalTally::default();

    for entry in entries.flatten() {
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        // Links and junctions point somewhere else: counting them would
        // double count (or loop forever).
        if file_type.is_symlink() {
            ctx.skipped_links.fetch_add(1, Ordering::Relaxed);
            continue;
        }
        let entry_name = entry.file_name().to_string_lossy().into_owned();
        if file_type.is_dir() {
            sub_dirs.push((entry.path(), entry_name));
            continue;
        }
        let Ok(metadata) = entry.metadata() else {
            continue;
        };
        let mut size = metadata.len();
        if is_cloud_only(&metadata) {
            ctx.cloud_only.fetch_add(size, Ordering::Relaxed);
            size = 0;
        }
        let modified = metadata.modified().ok().and_then(unix_secs);
        let extension = extension_of(&entry_name);
        let category = Category::from_extension(extension.as_deref());

        node.own_files += 1;
        node.own_size += size;
        node.newest = node.newest.max(modified);
        tally.add(extension, category, size);

        ctx.counters.files.fetch_add(1, Ordering::Relaxed);
        ctx.counters.bytes.fetch_add(size, Ordering::Relaxed);

        if size >= ctx.top.floor.load(Ordering::Relaxed)
            || size >= ctx.options.big_file_threshold
            || size >= ctx.options.old_file_min_size
        {
            let full_path = entry.path().display().to_string();
            let ranked = Ranked {
                size,
                path: full_path.clone(),
                modified,
                category,
            };
            if size >= ctx.options.old_file_min_size
                && modified.is_some_and(|m| m < ctx.old_before)
            {
                ctx.old.offer(ranked.clone());
            }
            if size >= ctx.options.big_file_threshold {
                node.big_files.push(FileEntry {
                    path: full_path,
                    size,
                    modified,
                    category,
                });
            }
            ctx.top.offer(ranked);
        }
    }
    tally.merge_into(ctx);

    let children: Vec<DirNode> = sub_dirs
        .into_par_iter()
        .map(|(child_path, child_name)| scan_dir(&child_path, child_name, ctx))
        .collect();

    node.size = node.own_size;
    node.files = node.own_files;
    node.dirs = children.len() as u64;
    for child in &children {
        node.size += child.size;
        node.files += child.files;
        node.dirs += child.dirs;
        node.newest = node.newest.max(child.newest);
    }
    node.children = children;
    fold_small_children(&mut node, ctx.options);

    node.big_files.sort_by_key(|item| std::cmp::Reverse(item.size));
    node.big_files.truncate(20);
    node
}

/// Keeps the biggest sub-folders and folds the rest into one total, so a
/// whole-drive scan stays at tens of MB of memory instead of hundreds.
fn fold_small_children(node: &mut DirNode, options: &ScanOptions) {
    node.children.sort_by(|a, b| b.size.cmp(&a.size).then_with(|| a.name.cmp(&b.name)));
    let min_size = (node.size / 2000).max(MB);
    let mut keep = 0;
    for (index, child) in node.children.iter().enumerate() {
        let always = index < options.keep_children_min;
        if index >= options.keep_children_max || (!always && child.size < min_size) {
            break;
        }
        keep = index + 1;
    }
    for folded in node.children.drain(keep..) {
        node.folded_size += folded.size;
        node.folded_count += 1;
    }
}

pub fn scan(
    options: &ScanOptions,
    cancel: &AtomicBool,
    counters: &ScanCounters,
) -> Result<ScanResult, StorageError> {
    let started = Instant::now();
    let root_meta =
        fs::metadata(&options.root).map_err(|error| StorageError::io(&options.root, error))?;
    if !root_meta.is_dir() {
        return Err(StorageError::Refused(format!(
            "{} isn't a folder.",
            options.root.display()
        )));
    }

    let now = crate::util::now_secs();
    let ctx = Context {
        options,
        cancel,
        counters,
        top: TopFiles::new(options.top_files_limit),
        old: TopFiles::new(options.top_files_limit / 2),
        old_before: now - (options.old_file_days as i64) * 86_400,
        categories: Mutex::new(HashMap::new()),
        extensions: Mutex::new(HashMap::new()),
        denied_examples: Mutex::new(Vec::new()),
        skipped_links: AtomicU64::new(0),
        cloud_only: AtomicU64::new(0),
    };

    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(options.threads.max(1))
        .stack_size(8 * MB as usize)
        .thread_name(|i| format!("bpz-scan-{i}"))
        .build()
        .map_err(|error| StorageError::Refused(format!("Couldn't start the scan: {error}")))?;

    let root_name = options.root.display().to_string();
    let root = pool.install(|| scan_dir(&options.root, root_name.clone(), &ctx));

    if cancel.load(Ordering::Relaxed) {
        return Err(StorageError::Cancelled);
    }

    let mut categories: Vec<CategoryStat> = ctx
        .categories
        .into_inner()
        .unwrap_or_default()
        .into_iter()
        .map(|(category, (bytes, files))| CategoryStat {
            category,
            label: category.label().to_string(),
            bytes,
            files,
        })
        .collect();
    categories.sort_by_key(|item| std::cmp::Reverse(item.bytes));

    let mut extensions: Vec<ExtensionStat> = ctx
        .extensions
        .into_inner()
        .unwrap_or_default()
        .into_iter()
        .map(|(extension, (bytes, files))| ExtensionStat {
            extension,
            bytes,
            files,
        })
        .collect();
    extensions.sort_by_key(|item| std::cmp::Reverse(item.bytes));
    extensions.truncate(40);

    let stats = ScanStats {
        files: root.files,
        dirs: root.dirs,
        bytes: root.size,
        denied_dirs: counters.denied.load(Ordering::Relaxed),
        denied_examples: ctx.denied_examples.into_inner().unwrap_or_default(),
        skipped_links: ctx.skipped_links.load(Ordering::Relaxed),
        cloud_only_bytes: ctx.cloud_only.load(Ordering::Relaxed),
        elapsed_ms: started.elapsed().as_millis() as u64,
    };

    Ok(ScanResult {
        root_path: root_name,
        root,
        top_files: ctx.top.into_sorted(),
        old_files: ctx.old.into_sorted(),
        categories,
        extensions,
        stats,
        finished_at: crate::util::unix_secs(SystemTime::now()).unwrap_or(now),
    })
}

// ---------------------------------------------------------------------------
// Views for the UI: one folder at a time, addressed by child indexes.

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChildView {
    pub index: u32,
    pub name: String,
    pub size: u64,
    pub files: u64,
    pub dirs: u64,
    pub newest: Option<i64>,
    pub denied: bool,
    pub has_children: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NodeView {
    pub index_path: Vec<u32>,
    pub name: String,
    pub path: String,
    pub size: u64,
    pub files: u64,
    pub dirs: u64,
    pub newest: Option<i64>,
    pub denied: bool,
    pub own_size: u64,
    pub own_files: u64,
    pub folded_size: u64,
    pub folded_count: u64,
    pub children: Vec<ChildView>,
    pub big_files: Vec<FileEntry>,
    /// Names from the drive down to here, for the breadcrumb.
    pub trail: Vec<String>,
}

impl ScanResult {
    pub fn node(&self, index_path: &[u32]) -> Option<(&DirNode, PathBuf, Vec<String>)> {
        let mut node = &self.root;
        let mut path = PathBuf::from(&self.root_path);
        let mut trail = vec![self.root_path.clone()];
        for &index in index_path {
            node = node.children.get(index as usize)?;
            path.push(&node.name);
            trail.push(node.name.clone());
        }
        Some((node, path, trail))
    }

    pub fn view(&self, index_path: &[u32]) -> Option<NodeView> {
        let (node, path, trail) = self.node(index_path)?;
        Some(NodeView {
            index_path: index_path.to_vec(),
            name: node.name.clone(),
            path: path.display().to_string(),
            size: node.size,
            files: node.files,
            dirs: node.dirs,
            newest: node.newest,
            denied: node.denied,
            own_size: node.own_size,
            own_files: node.own_files,
            folded_size: node.folded_size,
            folded_count: node.folded_count,
            children: node
                .children
                .iter()
                .enumerate()
                .map(|(index, child)| ChildView {
                    index: index as u32,
                    name: child.name.clone(),
                    size: child.size,
                    files: child.files,
                    dirs: child.dirs,
                    newest: child.newest,
                    denied: child.denied,
                    has_children: !child.children.is_empty() || child.own_files > 0,
                })
                .collect(),
            big_files: node.big_files.clone(),
            trail,
        })
    }

    /// Finds the folder holding `path` (or the deepest kept folder above it),
    /// so the UI can jump from a big file to its folder in the map.
    pub fn locate(&self, path: &str) -> Vec<u32> {
        let root_key = crate::util::path_key(Path::new(&self.root_path));
        let target_key = crate::util::path_key(Path::new(path));
        let Some(rest) = target_key.strip_prefix(&root_key) else {
            return Vec::new();
        };
        let mut indexes = Vec::new();
        let mut node = &self.root;
        for segment in rest.split('\\').filter(|s| !s.is_empty()) {
            let found = node
                .children
                .iter()
                .position(|child| child.name.to_lowercase() == segment);
            match found {
                Some(index) => {
                    indexes.push(index as u32);
                    node = &node.children[index];
                }
                None => break,
            }
        }
        indexes
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn write_file(path: &Path, bytes: usize) {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        let mut file = fs::File::create(path).unwrap();
        file.write_all(&vec![7u8; bytes]).unwrap();
    }

    fn small_options(root: &Path) -> ScanOptions {
        let mut options = ScanOptions::new(root);
        options.big_file_threshold = 1000;
        options.old_file_min_size = 10;
        options.top_files_limit = 3;
        options.keep_children_min = 2;
        options
    }

    #[test]
    fn totals_add_up_and_biggest_first() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        write_file(&root.join("games/fivem/cache/a.bin"), 3000);
        write_file(&root.join("games/fivem/cache/b.bin"), 500);
        write_file(&root.join("videos/clip.mp4"), 5000);
        write_file(&root.join("notes.txt"), 10);

        let counters = ScanCounters::default();
        let cancel = AtomicBool::new(false);
        let result = scan(&small_options(root), &cancel, &counters).unwrap();

        assert_eq!(result.root.size, 8510);
        assert_eq!(result.root.files, 4);
        assert_eq!(result.root.own_size, 10);
        assert_eq!(result.root.children[0].name, "videos");
        assert_eq!(result.root.children[1].name, "games");
        assert_eq!(result.stats.files, 4);
        assert_eq!(counters.snapshot().bytes, 8510);

        // Top files keeps the 3 biggest, biggest first.
        let sizes: Vec<u64> = result.top_files.iter().map(|f| f.size).collect();
        assert_eq!(sizes, vec![5000, 3000, 500]);
        assert_eq!(result.top_files[0].category, Category::Video);

        // Videos are the biggest category.
        assert_eq!(result.categories[0].category, Category::Video);
        assert_eq!(result.categories[0].bytes, 5000);
    }

    #[test]
    fn views_and_locate_follow_the_tree() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        write_file(&root.join("games/fivem/cache/a.bin"), 3000);
        write_file(&root.join("videos/clip.mp4"), 5000);
        let result = scan(
            &small_options(root),
            &AtomicBool::new(false),
            &ScanCounters::default(),
        )
        .unwrap();

        let top = result.view(&[]).unwrap();
        assert_eq!(top.children.len(), 2);
        let games_index = top.children.iter().find(|c| c.name == "games").unwrap().index;
        let games = result.view(&[games_index]).unwrap();
        assert!(games.path.ends_with("games"));
        assert_eq!(games.trail.len(), 2);

        let found = result.locate(&root.join("games/fivem/cache/a.bin").display().to_string());
        assert_eq!(found.len(), 3);
        let (node, _, _) = result.node(&found).unwrap();
        assert_eq!(node.name, "cache");
        assert_eq!(node.big_files.len(), 1);

        assert!(result.view(&[99]).is_none());
    }

    #[test]
    fn small_folders_are_folded_but_still_counted() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        for i in 0..20 {
            write_file(&root.join(format!("tiny{i:02}/f.txt")), 10);
        }
        write_file(&root.join("big/f.bin"), 2 * MB as usize);
        let result = scan(
            &small_options(root),
            &AtomicBool::new(false),
            &ScanCounters::default(),
        )
        .unwrap();
        // "big" plus one more always-kept folder; the rest folded.
        assert_eq!(result.root.children.len(), 2);
        assert_eq!(result.root.children[0].name, "big");
        assert_eq!(result.root.folded_count, 19);
        assert_eq!(result.root.size, 2 * MB + 200);
        assert_eq!(result.root.dirs, 21);
    }

    #[test]
    fn cancelling_stops_the_scan() {
        let dir = tempfile::tempdir().unwrap();
        write_file(&dir.path().join("a/b.txt"), 10);
        let cancel = AtomicBool::new(true);
        let result = scan(&small_options(dir.path()), &cancel, &ScanCounters::default());
        assert!(matches!(result, Err(StorageError::Cancelled)));
    }

    #[test]
    fn missing_root_is_a_plain_error() {
        let result = scan(
            &ScanOptions::new("/definitely/not/here"),
            &AtomicBool::new(false),
            &ScanCounters::default(),
        );
        assert!(matches!(result, Err(StorageError::Io { .. })));
    }

    #[cfg(unix)]
    #[test]
    fn links_are_not_followed() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        write_file(&root.join("real/data.bin"), 4000);
        std::os::unix::fs::symlink(root.join("real"), root.join("link")).unwrap();
        let result = scan(
            &small_options(root),
            &AtomicBool::new(false),
            &ScanCounters::default(),
        )
        .unwrap();
        assert_eq!(result.root.size, 4000);
        assert_eq!(result.stats.skipped_links, 1);
    }

    #[cfg(unix)]
    #[test]
    fn locked_folders_are_reported_not_fatal() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        write_file(&root.join("open/a.txt"), 10);
        let locked = root.join("locked");
        fs::create_dir(&locked).unwrap();
        fs::set_permissions(&locked, fs::Permissions::from_mode(0o000)).unwrap();
        let result = scan(
            &small_options(root),
            &AtomicBool::new(false),
            &ScanCounters::default(),
        );
        fs::set_permissions(&locked, fs::Permissions::from_mode(0o755)).unwrap();
        let result = result.unwrap();
        // Root can read everything, so only check when we're not root.
        if result.stats.denied_dirs > 0 {
            assert_eq!(result.stats.denied_dirs, 1);
            assert!(result.stats.denied_examples[0].ends_with("locked"));
        }
        assert_eq!(result.root.size, 10);
    }
}
