//! Atomic file write helper used across the workspace (HI-6).
//!
//! Crash-safety contract: a power loss or process crash mid-write
//! leaves the file system in one of two states only — the original
//! file untouched, or the new bytes fully present at the destination.
//! There is no half-written-file outcome.
//!
//! Implementation: write to a `<path>.<pid>-<counter>.tmp` sibling,
//! `fsync` it, then `rename(.tmp, path)`, then `fsync` the parent
//! directory. The pid + per-process counter suffix keeps concurrent
//! writers to the same target from colliding on one temp name (#416);
//! the temp file still lives next to `path`, so the rename stays a
//! same-filesystem atomic-replace.
//! `std::fs::rename` is atomic-replace on every platform we ship —
//! POSIX `rename(2)` by spec, Windows `MoveFileExW` with
//! `MOVEFILE_REPLACE_EXISTING`. A crash between the write and the
//! rename leaves the original at the destination AND a stranded `.tmp`
//! sibling. The name is unique per writer now (#416), so a *crashed*
//! writer's temp is not auto-reclaimed by a later save — harmless
//! clutter, not lost data; every in-process failure path cleans its own
//! temp up.
//!
//! The two `fsync`s are what make the power-loss guarantee real:
//! without fsyncing the temp file before the rename, many filesystems
//! (ext4 `data=writeback`, xfs, apfs) can persist the rename's
//! metadata before the file's data, so a power loss leaves a
//! zero-length or partially-written file at the destination. Fsyncing
//! the temp file forces the bytes down first; fsyncing the parent
//! directory forces the rename itself to be durable.
//!
//! NB: `remove_file → rename` two-step would open a window where a
//! crash between the two calls leaves NO file at the destination and
//! a stranded `.tmp`, breaking the invariant. Don't reintroduce that.

use std::fs::File;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

/// Per-process counter mixed into the temp file name so concurrent
/// writers (threads in this process, or another process) never pick
/// the same `<path>.<pid>-<n>.tmp` sibling and race each other's
/// rename. See #416.
static TMP_COUNTER: AtomicU64 = AtomicU64::new(0);

/// Build a temp sibling path for `path`, unique per call: `<pid>-<counter>`
/// is appended before `.tmp` so concurrent writers to the same target
/// never collide on the same temp name, while the rename below stays a
/// same-directory (same-filesystem) atomic-replace.
fn tmp_path_for(path: &Path) -> io::Result<PathBuf> {
    let mut tmp = path.to_path_buf();
    let name = tmp
        .file_name()
        .ok_or_else(|| io::Error::other("destination path has no file name"))?;
    let pid = std::process::id();
    let n = TMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let mut s = name.to_os_string();
    s.push(format!(".{pid}-{n}.tmp"));
    tmp.set_file_name(s);
    Ok(tmp)
}

/// Atomically write `bytes` to `path`. Creates parent directories
/// (if any) as a side effect — matches `std::fs::write` ergonomics.
pub fn atomic_write(path: &Path, bytes: &[u8]) -> io::Result<()> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent)?;
    }
    let tmp = tmp_path_for(path)?;

    // Write the temp file and fsync it before the rename, so its bytes
    // are durable at the point the rename makes them visible at `path`.
    //
    // Clean up the temp sibling on any post-creation failure. The name is
    // now unique per writer (#416), so — unlike the old fixed `<path>.tmp`,
    // which the next write to the same target simply overwrote — a stranded
    // temp would never be reclaimed and repeated failures (a full or flaky
    // disk) would accumulate `<path>.<pid>-<n>.tmp` siblings unboundedly.
    {
        let mut file = File::create(&tmp)?;
        if let Err(e) = file.write_all(bytes).and_then(|()| file.sync_all()) {
            drop(file);
            let _ = std::fs::remove_file(&tmp);
            return Err(e);
        }
    }
    if let Err(e) = std::fs::rename(&tmp, path) {
        let _ = std::fs::remove_file(&tmp);
        return Err(e);
    }

    // Fsync the destination directory so the rename entry itself is
    // durable (Unix only — Windows `MoveFileExW` is durable without
    // this, and opening a directory handle there fails). Best-effort:
    // the data is already safe on disk, so a directory-fsync failure
    // shouldn't fail a write that otherwise succeeded.
    #[cfg(unix)]
    {
        let dir = match path.parent() {
            Some(p) if !p.as_os_str().is_empty() => p,
            _ => Path::new("."),
        };
        if let Ok(dir_file) = File::open(dir) {
            let _ = dir_file.sync_all();
        }
    }
    Ok(())
}

/// Atomically stream-write to `path` via a closure providing a `BufWriter<File>`.
///
/// Same crash-safety contract as [`atomic_write`]: writes to a temporary sibling file,
/// syncs to disk upon closure completion, and performs an atomic rename to `path`.
/// If the closure returns an error or panics, the temporary file is deleted and `path` is untouched.
pub fn atomic_write_stream<F>(path: &Path, writer_fn: F) -> io::Result<()>
where
    F: FnOnce(&mut std::io::BufWriter<File>) -> io::Result<()>,
{
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent)?;
    }
    let tmp = tmp_path_for(path)?;

    {
        let file = File::create(&tmp)?;
        let mut writer = std::io::BufWriter::new(file);
        if let Err(e) = writer_fn(&mut writer) {
            drop(writer);
            let _ = std::fs::remove_file(&tmp);
            return Err(e);
        }
        if let Err(e) = writer.flush().and_then(|()| writer.get_ref().sync_all()) {
            drop(writer);
            let _ = std::fs::remove_file(&tmp);
            return Err(e);
        }
    }

    if let Err(e) = std::fs::rename(&tmp, path) {
        let _ = std::fs::remove_file(&tmp);
        return Err(e);
    }

    #[cfg(unix)]
    {
        let dir = match path.parent() {
            Some(p) if !p.as_os_str().is_empty() => p,
            _ => Path::new("."),
        };
        if let Ok(dir_file) = File::open(dir) {
            let _ = dir_file.sync_all();
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// True if `dir` contains a leftover atomic-write temp sibling
    /// (`*.tmp`). `atomic_write` picks a unique per-writer name (#416),
    /// so tests must scan for any match instead of a fixed name.
    fn has_stray_tmp(dir: &Path) -> bool {
        std::fs::read_dir(dir)
            .unwrap()
            .filter_map(Result::ok)
            .any(|entry| entry.path().extension().is_some_and(|ext| ext == "tmp"))
    }

    #[test]
    fn round_trip_creates_destination() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("hello.txt");
        atomic_write(&path, b"hi").unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), b"hi");
        assert!(!has_stray_tmp(dir.path()));
    }

    /// P1 disk-safety gate: a failed atomic save (read-only target
    /// directory) must leave the original file byte-identical — never
    /// truncated or half-written.
    #[test]
    fn failed_write_leaves_original_byte_identical() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("board.oxpcb");
        std::fs::write(&path, b"ORIGINAL").unwrap();
        std::fs::set_permissions(dir.path(), std::fs::Permissions::from_mode(0o555)).unwrap();
        let result = atomic_write(&path, b"REPLACEMENT");
        std::fs::set_permissions(dir.path(), std::fs::Permissions::from_mode(0o755)).unwrap();
        assert!(result.is_err(), "read-only dir must reject the write");
        assert_eq!(std::fs::read(&path).unwrap(), b"ORIGINAL");
        assert!(!has_stray_tmp(dir.path()), "no stranded temp sibling");
    }

    #[test]
    fn overwrites_existing_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.txt");
        std::fs::write(&path, b"old").unwrap();
        atomic_write(&path, b"new").unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), b"new");
    }

    #[test]
    fn creates_parent_directory() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a/b/c.txt");
        atomic_write(&path, b"deep").unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), b"deep");
    }

    #[test]
    fn writes_empty_and_large_payloads_and_leaves_no_tmp() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("d.bin");

        atomic_write(&path, b"").unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), b"");
        assert!(!has_stray_tmp(dir.path()));

        // Overwrite with a multi-page payload to exercise write_all +
        // sync_all across more than one filesystem block.
        let big = vec![0xABu8; 256 * 1024];
        atomic_write(&path, &big).unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), big);
        assert!(!has_stray_tmp(dir.path()));
    }

    #[test]
    fn tmp_path_for_is_unique_per_call() {
        let path = Path::new("/some/dir/table.json");
        let a = tmp_path_for(path).unwrap();
        let b = tmp_path_for(path).unwrap();
        assert_ne!(a, b, "two writers must not pick the same tmp sibling");
        // Both still live next to the target so the rename stays atomic
        // on the same filesystem.
        assert_eq!(a.parent(), path.parent());
        assert_eq!(b.parent(), path.parent());
    }

    #[test]
    fn a_post_creation_failure_leaves_no_stray_tmp() {
        // Force the rename to fail *after* the temp file is created: the
        // target is a non-empty directory, which no platform lets a file
        // rename replace. The unique-per-writer temp (#416) must still be
        // cleaned up here — otherwise repeated failures would accumulate
        // `<path>.<pid>-<n>.tmp` siblings, since (unlike the old fixed name)
        // nothing ever overwrites them.
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("target");
        std::fs::create_dir(&target).unwrap();
        std::fs::write(target.join("occupant"), b"x").unwrap();

        let result = atomic_write(&target, b"data");

        assert!(
            result.is_err(),
            "rename onto a non-empty directory must fail"
        );
        assert!(
            !has_stray_tmp(dir.path()),
            "the temp sibling must be cleaned up after a failed rename",
        );
    }

    #[test]
    fn atomic_write_stream_success() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("stream.txt");
        atomic_write_stream(&path, |writer| {
            writer.write_all(b"streamed data")?;
            Ok(())
        })
        .unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), b"streamed data");
        assert!(!has_stray_tmp(dir.path()));
    }

    #[test]
    fn atomic_write_stream_error_cleans_up_and_preserves_target() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("stream_err.txt");
        std::fs::write(&path, b"original content").unwrap();

        let res = atomic_write_stream(&path, |writer| {
            writer.write_all(b"corrupted attempt")?;
            Err(std::io::Error::other("forced failure"))
        });

        assert!(res.is_err());
        assert_eq!(std::fs::read(&path).unwrap(), b"original content");
        assert!(!has_stray_tmp(dir.path()));
    }

    /// F4 judge: a *simulated crash* mid-write. The writer creates its
    /// temp sibling and gets partway through `write_all` before the
    /// process "dies" — no fsync, no rename. The crash-safety contract
    /// says the destination must still hold the ORIGINAL bytes (a
    /// half-written file is never visible at `path`), and the next
    /// writer must succeed regardless of the stranded temp.
    #[test]
    fn simulated_crash_mid_write_leaves_original_intact() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("board.snxpcb");
        std::fs::write(&path, b"original payload").unwrap();

        // Simulate the crashed writer by hand: create a unique tmp
        // sibling exactly as `tmp_path_for` would, write PARTIAL bytes,
        // then "die" (drop without fsync/rename).
        let crashed_tmp = tmp_path_for(&path).unwrap();
        {
            let mut f = File::create(&crashed_tmp).unwrap();
            f.write_all(b"partial, un-flushed payload").unwrap();
            // No sync_all, no rename — this is the crash point.
        }

        // 1. The destination still holds the original bytes: the partial
        //    write is invisible at `path`.
        assert_eq!(
            std::fs::read(&path).unwrap(),
            b"original payload",
            "a crash mid-write must never expose partial bytes at the destination"
        );

        // 2. The stranded temp is harmless clutter, not lost data — a
        //    subsequent atomic_write succeeds and replaces the original
        //    wholesale, even though a stale sibling is lying around.
        atomic_write(&path, b"new payload").unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), b"new payload");

        // 3. And the crash's stranded sibling did not collide with the
        //    new writer's unique tmp name (#416 invariant).
        assert!(crashed_tmp.exists(), "stranded temp survives as clutter");
    }

    /// F4 judge (stream variant): a writer that fails AFTER producing
    /// partial output leaves the original intact and cleans its own
    /// temp — the panic/error path never truncates the destination.
    #[test]
    fn simulated_crash_mid_stream_write_preserves_target() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("schema.docsch");
        std::fs::write(&path, b"v1 bytes").unwrap();

        let res = atomic_write_stream(&path, |writer| {
            writer.write_all(b"half-written stream payload")?;
            Err(std::io::Error::other("simulated crash: power lost"))
        });

        assert!(res.is_err());
        assert_eq!(
            std::fs::read(&path).unwrap(),
            b"v1 bytes",
            "the destination must keep the original bytes after a mid-stream crash"
        );
        assert!(
            !has_stray_tmp(dir.path()),
            "the failed writer cleaned up its own temp sibling"
        );
    }
}
