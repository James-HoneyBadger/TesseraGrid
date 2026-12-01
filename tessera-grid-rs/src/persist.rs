//! Crash-safe, bounded persistence for user data.
//!
//! Every write that replaces an existing file goes through
//! [`write_atomic`]: the data is first written to a unique temporary file in
//! the destination directory, flushed to disk, and only then renamed over the
//! target. A rename within one directory is atomic on Linux, macOS and
//! Windows, so the target either appears complete or stays exactly as it was.
//! Reads are bounded with [`read_limited`] so a corrupt or hostile file cannot
//! drive an unbounded allocation before it is parsed.

use std::fs::File;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

/// Upper bound for a `config.json` document. Configs are a few hundred bytes;
/// anything near a megabyte is not a config file this build wrote.
pub const MAX_CONFIG_BYTES: u64 = 1024 * 1024;

/// Upper bound for `patterns.json`. A single exact-state entry can encode a
/// dense 4096×4096 checkerboard as roughly 34 MiB of RLE; 64 MiB leaves room
/// for several ordinary entries plus JSON overhead.
pub const MAX_LIBRARY_BYTES: u64 = 64 * 1024 * 1024;

/// Upper bound for an experiment definition JSON file.
///
/// The worst-case exact-state RLE (a 4096×4096 checkerboard) is about 34 MiB,
/// so 64 MiB admits every grid the engine can build.
pub const MAX_EXPERIMENT_BYTES: u64 = 64 * 1024 * 1024;

/// Upper bound for a `.tessera` state file, which stores the full cell buffer
/// as JSON numbers (up to ~50 MiB for a fully populated 4096×4096 grid).
pub const MAX_STATE_BYTES: u64 = 128 * 1024 * 1024;

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

/// A unique temporary-file name next to `path`.
///
/// The temporary file lives in the same directory as the destination so the
/// final [`std::fs::rename`] never crosses a filesystem boundary, which is what
/// makes the replacement atomic on every supported platform.
fn temp_sibling(path: &Path) -> PathBuf {
    let name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("file");
    let pid = std::process::id();
    let counter = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    path.with_file_name(format!(".{name}.tmp-{pid}-{counter}"))
}

/// Write `data` to `path`, replacing any existing file atomically.
///
/// The parent directory must already exist (callers that need it create it
/// first). On any failure the temporary file is removed and an existing
/// destination is left untouched. Best-effort directory sync follows the
/// rename on POSIX so the replacement itself is durable; Windows does not
/// support opening a directory as a file, so that step is skipped there.
pub fn write_atomic(path: &Path, data: &[u8]) -> Result<(), String> {
    let tmp = temp_sibling(path);
    let result = (|| -> std::io::Result<()> {
        let mut file = File::create(&tmp)?;
        file.write_all(data)?;
        file.sync_all()?;
        // Windows cannot rename over an open file; WASM has no filesystem, so
        // the drop is both unnecessary and a no-op there.
        #[cfg(not(target_arch = "wasm32"))]
        drop(file);
        std::fs::rename(&tmp, path)?;
        Ok(())
    })();

    if let Err(err) = result {
        let _ = std::fs::remove_file(&tmp);
        return Err(format!("cannot write {}: {err}", path.display()));
    }

    #[cfg(not(target_os = "windows"))]
    if let Some(parent) = path.parent() {
        if let Ok(dir) = File::open(parent) {
            let _ = dir.sync_all();
        }
    }

    Ok(())
}

/// Read at most `max_bytes` from `path`, rejecting larger files.
///
/// The read is capped with [`std::io::Read::take`] rather than trusting a
/// metadata size check, so a file that grows between the check and the read
/// still cannot drive an unbounded allocation.
pub fn read_limited(path: &Path, max_bytes: u64) -> Result<Vec<u8>, String> {
    let file = File::open(path).map_err(|err| format!("cannot read {}: {err}", path.display()))?;
    let mut buffer = Vec::new();
    file.take(max_bytes.saturating_add(1))
        .read_to_end(&mut buffer)
        .map_err(|err| format!("cannot read {}: {err}", path.display()))?;
    if buffer.len() as u64 > max_bytes {
        return Err(format!(
            "{} is larger than the {max_bytes}-byte limit",
            path.display()
        ));
    }
    Ok(buffer)
}

/// Read a UTF-8 text file with a size cap, for JSON configuration and state.
pub fn read_to_string_limited(path: &Path, max_bytes: u64) -> Result<String, String> {
    let bytes = read_limited(path, max_bytes)?;
    String::from_utf8(bytes).map_err(|err| format!("{} is not valid UTF-8: {err}", path.display()))
}

/// Read a UTF-8 text file with a size cap, returning `Ok(None)` when the file
/// does not exist so callers can fall back to defaults without string-matching
/// the OS error text.
pub fn read_to_string_optional(path: &Path, max_bytes: u64) -> Result<Option<String>, String> {
    let file = match File::open(path) {
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(err) => return Err(format!("cannot read {}: {err}", path.display())),
        Ok(file) => file,
    };
    let mut buffer = Vec::new();
    file.take(max_bytes.saturating_add(1))
        .read_to_end(&mut buffer)
        .map_err(|err| format!("cannot read {}: {err}", path.display()))?;
    if buffer.len() as u64 > max_bytes {
        return Err(format!(
            "{} is larger than the {max_bytes}-byte limit",
            path.display()
        ));
    }
    let text = String::from_utf8(buffer)
        .map_err(|err| format!("{} is not valid UTF-8: {err}", path.display()))?;
    Ok(Some(text))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("tessera-persist-{name}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("create scratch dir");
        dir
    }

    #[test]
    fn a_successful_save_leaves_only_the_final_file() {
        let dir = scratch_dir("ok");
        let path = dir.join("config.json");
        write_atomic(&path, b"{\"a\":1}").expect("write succeeds");
        assert_eq!(std::fs::read(&path).unwrap(), b"{\"a\":1}");
        let leftovers: Vec<_> = std::fs::read_dir(&dir)
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .filter(|name| name.to_string_lossy().contains(".tmp-"))
            .collect();
        assert!(
            leftovers.is_empty(),
            "no temporary files left: {leftovers:?}"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn replacing_an_existing_file_preserves_content_on_success() {
        let dir = scratch_dir("replace");
        let path = dir.join("library.json");
        write_atomic(&path, b"old").unwrap();
        write_atomic(&path, b"new").unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), b"new");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_missing_parent_directory_is_an_error_and_leaves_nothing() {
        let dir = scratch_dir("missing-parent");
        let missing = dir.join("no-such-dir").join("out.json");
        assert!(write_atomic(&missing, b"data").is_err());
        assert!(!missing.exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_directory_destination_is_rejected_and_the_directory_is_kept() {
        let dir = scratch_dir("dir-target");
        let target = dir.join("existing-dir");
        std::fs::create_dir_all(&target).unwrap();
        assert!(write_atomic(&target, b"data").is_err());
        assert!(target.is_dir(), "the existing directory must be preserved");
        let leftovers: Vec<_> = std::fs::read_dir(&dir)
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .filter(|name| name.to_string_lossy().contains(".tmp-"))
            .collect();
        assert!(
            leftovers.is_empty(),
            "temporary files cleaned up: {leftovers:?}"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_failed_write_preserves_the_previous_file() {
        // Simulate a write failure by pointing the temp at a path whose parent
        // is a regular file: the write fails before any rename can happen.
        let dir = scratch_dir("preserve");
        let blocker = dir.join("blocker");
        std::fs::write(&blocker, b"not a dir").unwrap();
        let path = blocker.join("config.json");
        assert!(write_atomic(&path, b"new").is_err());
        assert_eq!(std::fs::read(&blocker).unwrap(), b"not a dir");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn limited_reads_reject_oversized_files() {
        let dir = scratch_dir("oversize");
        let path = dir.join("big.json");
        std::fs::write(&path, vec![b'x'; 100]).unwrap();
        let err = read_limited(&path, 64).expect_err("oversized read must fail");
        assert!(err.contains("limit"), "{err}");
        assert!(read_limited(&path, 100).is_ok());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn limited_reads_cap_the_allocation_directly() {
        let dir = scratch_dir("cap");
        let path = dir.join("data.bin");
        std::fs::write(&path, vec![0u8; 10_000]).unwrap();
        // A tiny cap must return at most cap+1 bytes, not the whole file.
        let err = read_limited(&path, 8).expect_err("must reject");
        assert!(err.contains("limit"), "{err}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn non_utf8_files_are_rejected_when_read_as_text() {
        let dir = scratch_dir("utf8");
        let path = dir.join("bad.json");
        std::fs::write(&path, [0xff, 0xfe, 0x00]).unwrap();
        let err = read_to_string_limited(&path, 64).expect_err("invalid UTF-8 must fail");
        assert!(err.contains("UTF-8"), "{err}");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
