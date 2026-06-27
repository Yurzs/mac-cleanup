use std::os::unix::fs::MetadataExt;
use std::path::Path;
use walkdir::WalkDir;

/// Computes the disk usage of a path recursively.
/// Uses `max(blocks * 512, len)` so APFS inline-stored files (blocks = 0)
/// still contribute their logical size rather than being silently ignored.
pub fn dir_size(path: &Path) -> u64 {
    if path.is_file() {
        return path
            .metadata()
            .map(|m| (m.blocks() * 512).max(m.len()))
            .unwrap_or(0);
    }
    WalkDir::new(path)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().is_file())
        .filter_map(|e| e.metadata().ok())
        .map(|m| (m.blocks() * 512).max(m.len()))
        .sum()
}
