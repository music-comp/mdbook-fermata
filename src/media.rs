//! Own the generated namespace and recover interrupted directory swaps.
use anyhow::{Context, Result, ensure};
use fd_lock::RwLock;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs,
    path::{Component, Path, PathBuf},
};

const MARKER: &str = ".mdbook-fermata.md";
const TRANSACTION: &str = ".mdbook-fermata-transaction";
const LOCK: &str = ".mdbook-fermata.lock";
const MAGIC: &str = "mdbook-fermata generation 1";
const TX_MAGIC: &str = "mdbook-fermata transaction 1";

pub(crate) type Files = BTreeMap<PathBuf, Vec<u8>>;
type Snapshot = BTreeMap<String, String>;

fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn mode(meta: &fs::Metadata) -> u32 {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        meta.permissions().mode() & 0o7777
    }
    #[cfg(not(unix))]
    {
        u32::from(meta.permissions().readonly())
    }
}

fn set_mode(path: &Path, value: u32) -> Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(value))?;
    }
    #[cfg(not(unix))]
    {
        let mut p = fs::metadata(path)?.permissions();
        p.set_readonly(value != 0);
        fs::set_permissions(path, p)?;
    }
    Ok(())
}

fn metadata(path: &Path) -> Result<Option<fs::Metadata>> {
    match fs::symlink_metadata(path) {
        Ok(m) => {
            ensure!(
                !m.file_type().is_symlink(),
                "refusing symlink {}",
                path.display()
            );
            Ok(Some(m))
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.into()),
    }
}

fn relative_name(path: &Path) -> Result<&str> {
    ensure!(
        !path.as_os_str().is_empty()
            && path.components().all(|c| matches!(c, Component::Normal(_))),
        "unsafe path {}",
        path.display()
    );
    path.to_str().context("non-UTF-8 media path")
}

fn snapshot(root: &Path) -> Result<Option<Snapshot>> {
    let Some(meta) = metadata(root)? else {
        return Ok(None);
    };
    ensure!(meta.is_dir(), "expected directory {}", root.display());
    fn walk(root: &Path, dir: &Path, result: &mut Snapshot) -> Result<()> {
        for entry in fs::read_dir(dir)? {
            let path = entry?.path();
            let meta = metadata(&path)?.context("media changed during inspection")?;
            let name = relative_name(path.strip_prefix(root)?)?.to_owned();
            if meta.is_dir() {
                result.insert(name, format!("d:{}", mode(&meta)));
                walk(root, &path, result)?;
            } else {
                ensure!(meta.is_file(), "unexpected file type {}", path.display());
                result.insert(
                    name,
                    format!("f:{}:{}", mode(&meta), digest(&fs::read(&path)?)),
                );
            }
        }
        Ok(())
    }
    let mut result = Snapshot::new();
    walk(root, root, &mut result)?;
    Ok(Some(result))
}

fn owned_name(name: &str) -> bool {
    let path = Path::new(name);
    let mut components = path.components();
    let Some(Component::Normal(folder)) = components.next() else {
        return false;
    };
    let Some(folder) = folder.to_str() else {
        return false;
    };
    if folder.len() != 20
        || !folder
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
    {
        return false;
    }
    let Some(Component::Normal(file)) = components.next() else {
        return false;
    };
    if components.next().is_some() {
        return false;
    }
    let Some(file) = file.to_str() else {
        return false;
    };
    matches!(file, "score.musicxml" | "score.mid" | "preview.wav")
        || file
            .strip_prefix("page-")
            .and_then(|s| s.strip_suffix(".png"))
            .is_some_and(|n| {
                !n.is_empty() && !n.starts_with('0') && n.bytes().all(|b| b.is_ascii_digit())
            })
}

fn inventory(root: &Path, snap: &Snapshot, source: &str) -> Result<BTreeMap<String, String>> {
    ensure!(
        !snap
            .keys()
            .any(|name| name != MARKER && name.eq_ignore_ascii_case(MARKER)),
        "conflicting media marker"
    );
    if !snap.contains_key(MARKER) {
        ensure!(
            snap.is_empty(),
            "nonempty unmarked media namespace {}",
            root.display()
        );
        return Ok(BTreeMap::new());
    }
    let contents = fs::read_to_string(root.join(MARKER))?;
    let payload = contents
        .strip_prefix("# mdbook-fermata ownership inventory\n\n```json\n")
        .and_then(|s| s.strip_suffix("\n```\n"))
        .context("invalid media ownership marker")?;
    let value: Value = serde_json::from_str(payload).context("invalid media ownership marker")?;
    ensure!(
        value["format"] == MAGIC && value["source"] == source,
        "unrecognized or cross-source media ownership marker"
    );
    let files: BTreeMap<String, String> =
        serde_json::from_value(value["files"].clone()).context("invalid media inventory")?;
    for (name, hash) in &files {
        ensure!(
            owned_name(name) && hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit()),
            "invalid owned path or digest {name}"
        );
        let value = snap
            .get(name)
            .with_context(|| format!("missing owned file {name}"))?;
        ensure!(
            value.starts_with("f:") && value.ends_with(&format!(":{hash}")),
            "modified owned file {name}"
        );
    }
    Ok(files)
}

fn marker_bytes(source: &str, desired: &Files) -> Result<Vec<u8>> {
    let mut hashes = BTreeMap::new();
    for (name, bytes) in desired {
        let name = relative_name(name)?;
        ensure!(owned_name(name), "invalid generated media path {name}");
        hashes.insert(name, digest(bytes));
    }
    let payload =
        serde_json::to_string_pretty(&json!({"format": MAGIC, "source": source, "files": hashes}))?;
    Ok(format!("# mdbook-fermata ownership inventory\n\n```json\n{payload}\n```\n").into_bytes())
}

fn file_entry(bytes: &[u8], permissions: u32) -> String {
    format!("f:{permissions}:{}", digest(bytes))
}

#[cfg(unix)]
const FILE_MODE: u32 = 0o644;
#[cfg(not(unix))]
const FILE_MODE: u32 = 0;
#[cfg(unix)]
const DIR_MODE: u32 = 0o755;
#[cfg(not(unix))]
const DIR_MODE: u32 = 0;

fn planned_snapshot(
    old: Option<&Snapshot>,
    owned: &BTreeMap<String, String>,
    desired: &Files,
    marker: &[u8],
) -> Result<Snapshot> {
    let mut result = Snapshot::new();
    if let Some(old) = old {
        for (name, value) in old {
            if name == MARKER || owned.contains_key(name) {
                continue;
            }
            let path = Path::new(name);
            let generated_dir = value.starts_with("d:")
                && owned
                    .keys()
                    .any(|file| Path::new(file).parent() == Some(path));
            let has_unowned = old.keys().any(|other| {
                other != name && Path::new(other).starts_with(path) && !owned.contains_key(other)
            });
            if !generated_dir || has_unowned {
                result.insert(name.clone(), value.clone());
            }
        }
    }
    for (name, bytes) in desired {
        let name = relative_name(name)?;
        ensure!(owned_name(name), "invalid generated media path {name}");
        ensure!(
            !result.keys().any(|other| other.eq_ignore_ascii_case(name)),
            "generated media conflicts with unowned file {name}"
        );
        let parent = Path::new(name)
            .parent()
            .context("missing media folder")?
            .to_str()
            .context("invalid media folder")?;
        result
            .entry(parent.to_owned())
            .or_insert_with(|| format!("d:{DIR_MODE}"));
        result.insert(name.to_owned(), file_entry(bytes, FILE_MODE));
    }
    ensure!(
        !result.keys().any(|name| name.eq_ignore_ascii_case(MARKER)),
        "conflicting media marker"
    );
    result.insert(MARKER.to_owned(), file_entry(marker, FILE_MODE));
    Ok(result)
}

fn write_stage(
    stage: &Path,
    old: &Path,
    planned: &Snapshot,
    desired: &Files,
    marker: &[u8],
) -> Result<()> {
    fs::create_dir(stage)?;
    set_mode(stage, DIR_MODE)?;
    // Populate directories before files and restore their original modes last.
    let mut directories = Vec::new();
    for (name, kind) in planned {
        if let Some(mode) = kind.strip_prefix("d:") {
            let dest = stage.join(name);
            fs::create_dir_all(&dest)?;
            let permissions = mode.parse::<u32>()?;
            directories.push((dest, permissions));
        }
    }
    for (name, kind) in planned {
        if kind.starts_with("d:") || name == MARKER {
            continue;
        }
        let dest = stage.join(name);
        if let Some(bytes) = desired.get(Path::new(name)) {
            fs::write(&dest, bytes)?;
            set_mode(&dest, FILE_MODE)?;
        } else {
            fs::copy(old.join(name), &dest)
                .with_context(|| format!("preserving unowned {name}"))?;
        }
    }
    fs::write(stage.join(MARKER), marker)?;
    set_mode(&stage.join(MARKER), FILE_MODE)?;
    for (path, permissions) in directories.into_iter().rev() {
        set_mode(&path, permissions)?;
    }
    Ok(())
}

fn subset(actual: &Snapshot, expected: &Snapshot) -> bool {
    actual
        .iter()
        .all(|(key, value)| expected.get(key) == Some(value))
}

trait Operations {
    fn prepare(
        &self,
        stage: &Path,
        old: &Path,
        planned: &Snapshot,
        desired: &Files,
        marker: &[u8],
    ) -> Result<()> {
        write_stage(stage, old, planned, desired, marker)
    }
    fn rename(&self, from: &Path, to: &Path) -> std::io::Result<()> {
        fs::rename(from, to)
    }
    fn remove_dir(&self, path: &Path) -> std::io::Result<()> {
        fs::remove_dir_all(path)
    }
}

struct Filesystem;
impl Operations for Filesystem {}

fn recover(tx: &Path, dest: &Path, source: &str, ops: &impl Operations) -> Result<()> {
    let Some(meta) = metadata(tx)? else {
        return Ok(());
    };
    ensure!(
        meta.is_dir(),
        "unrecognized transaction path {}",
        tx.display()
    );
    let marker = tx.join("state.json");
    let marker_meta = metadata(&marker)?.context("unrecognized transaction without marker")?;
    ensure!(marker_meta.is_file(), "invalid transaction marker");
    let state: Value =
        serde_json::from_slice(&fs::read(marker)?).context("invalid transaction marker")?;
    ensure!(
        state["format"] == TX_MAGIC && state["source"] == source,
        "unrecognized or cross-source transaction marker"
    );
    let old: Option<Snapshot> = serde_json::from_value(state["old"].clone())?;
    let new: Snapshot = serde_json::from_value(state["new"].clone())?;
    for entry in fs::read_dir(tx)? {
        let name = entry?.file_name();
        ensure!(
            name == "state.json" || name == "stage" || name == "backup",
            "unrecognized transaction content"
        );
    }
    let stage = tx.join("stage");
    let backup = tx.join("backup");
    let staged = snapshot(&stage)?;
    let backed = snapshot(&backup)?;
    let current = snapshot(dest)?;
    // Validate all paths before making any recovery changes.
    if let Some(actual) = &staged {
        ensure!(subset(actual, &new), "modified transaction stage");
    }
    if let Some(actual) = &backed {
        ensure!(
            old.as_ref()
                .is_some_and(|expected| subset(actual, expected)),
            "modified transaction backup"
        );
    }
    if current.as_ref() == Some(&new) {
        // New generation committed. A partially removed backup is safe to finish
        // only if every remaining entry matches the recorded old snapshot.
        if backed.is_some() {
            ops.remove_dir(&backup)
                .context("cleaning committed backup")?;
        }
    } else if current.is_none() && backed.is_some() {
        ensure!(
            backed == old,
            "incomplete transaction backup cannot be restored"
        );
        ops.rename(&backup, dest)
            .context("restoring previous media generation")?;
    } else {
        ensure!(
            current == old && backed.is_none(),
            "ambiguous media transaction state"
        );
    }
    if staged.is_some() {
        ops.remove_dir(&stage)
            .context("removing recognized stage")?;
    }
    // Remove the recognized transaction from its fixed location atomically.
    // A crash during deletion can leave only a private preparation directory.
    let finished = tempfile::Builder::new()
        .prefix(".mdbook-fermata-prepare-")
        .tempdir_in(tx.parent().context("transaction has no parent")?)?;
    fs::rename(tx, finished.path().join("finished"))?;
    finished.close()?;
    Ok(())
}

pub(crate) fn publish(book_root: &Path, source: &Path, desired: &Files) -> Result<()> {
    publish_with(book_root, source, desired, &Filesystem)
}

fn publish_with(
    book_root: &Path,
    source: &Path,
    desired: &Files,
    ops: &impl Operations,
) -> Result<()> {
    ensure!(
        source != book_root && source.starts_with(book_root),
        "transactional source must be a named child of the book root"
    );
    let source_id = relative_name(source.strip_prefix(book_root)?)?;
    let dest = source.join("fermata-media");
    let tx = book_root.join(TRANSACTION);
    if desired.is_empty()
        && metadata(&tx)?.is_none()
        && (metadata(&dest)?.is_none() || metadata(&dest.join(MARKER))?.is_none())
    {
        return Ok(());
    }
    let lock_path = book_root.join(LOCK);
    if let Some(meta) = metadata(&lock_path)? {
        ensure!(meta.is_file() && meta.len() == 0, "unrecognized lock file");
    }
    let file = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(&lock_path)?;
    let mut lock = RwLock::new(file);
    let _guard = lock
        .try_write()
        .context("book media is locked by another build")?;
    recover(&tx, &dest, source_id, ops)?;
    let old = snapshot(&dest)?;
    let owned = match &old {
        Some(s) => inventory(&dest, s, source_id)?,
        None => BTreeMap::new(),
    };
    let marker = marker_bytes(source_id, desired)?;
    let new = planned_snapshot(old.as_ref(), &owned, desired, &marker)?;
    if old.as_ref() == Some(&new) {
        return Ok(());
    }

    // Build outside the recognized transaction path. An interruption during
    // a file write can leave an incomplete private preparation directory.
    let temp = tempfile::Builder::new()
        .prefix(".mdbook-fermata-prepare-")
        .tempdir_in(book_root)?;
    let prepared_stage = temp.path().join("stage");
    ops.prepare(&prepared_stage, &dest, &new, desired, &marker)?;
    ensure!(
        snapshot(&prepared_stage)?.as_ref() == Some(&new),
        "staged media differs from planned generation"
    );
    fs::write(
        temp.path().join("state.json"),
        serde_json::to_vec(
            &json!({"format": TX_MAGIC, "source": source_id, "old": old, "new": new}),
        )?,
    )?;
    ensure!(snapshot(&dest)? == old, "media changed before publication");
    fs::rename(temp.path(), &tx).context("installing complete transaction")?;
    let _ = temp.keep();
    let result = (|| -> Result<()> {
        let stage = tx.join("stage");
        ensure!(snapshot(&dest)? == old, "media changed before publication");
        if old.is_some() {
            ops.rename(&dest, &tx.join("backup"))
                .context("backing up media")?;
        }
        ops.rename(&stage, &dest)
            .context("committing staged media")?;
        Ok(())
    })();
    if let Err(error) = result {
        recover(&tx, &dest, source_id, ops)
            .context("rolling back media transaction; recovery journal retained")?;
        return Err(error);
    }
    if let Err(error) = recover(&tx, &dest, source_id, ops) {
        eprintln!("warning: committed media generation; cleanup deferred: {error:#}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    fn files(bytes: &[u8]) -> Files {
        [(
            PathBuf::from("0123456789abcdef0123/page-1.png"),
            bytes.to_vec(),
        )]
        .into()
    }

    fn setup() -> Result<(tempfile::TempDir, PathBuf, PathBuf)> {
        let root = tempfile::tempdir()?;
        let source = root.path().canonicalize()?.join("src");
        fs::create_dir(&source)?;
        let dest = source.join("fermata-media");
        Ok((root, source, dest))
    }

    struct FailRename(Cell<usize>, usize);
    impl Operations for FailRename {
        fn rename(&self, from: &Path, to: &Path) -> std::io::Result<()> {
            let count = self.0.get() + 1;
            self.0.set(count);
            if count == self.1 {
                Err(std::io::Error::other("injected rename failure"))
            } else {
                fs::rename(from, to)
            }
        }
    }

    struct FailCleanup;
    impl Operations for FailCleanup {
        fn remove_dir(&self, path: &Path) -> std::io::Result<()> {
            if path.file_name().is_some_and(|n| n == "backup") {
                Err(std::io::Error::other("injected cleanup failure"))
            } else {
                fs::remove_dir_all(path)
            }
        }
    }

    struct FailPreparation<'a>(&'a Path);
    impl Operations for FailPreparation<'_> {
        fn prepare(
            &self,
            stage: &Path,
            _old: &Path,
            _planned: &Snapshot,
            _desired: &Files,
            _marker: &[u8],
        ) -> Result<()> {
            assert!(!self.0.join(TRANSACTION).exists());
            fs::create_dir(stage)?;
            fs::write(stage.join("partial.png"), b"trunc")?;
            anyhow::bail!("injected preparation failure")
        }
    }

    #[test]
    fn test_partial_preparation_failure_leaves_old_generation_and_allows_retry() -> Result<()> {
        let (root, source, dest) = setup()?;
        let book = root.path().canonicalize()?;
        publish(&book, &source, &files(b"old"))?;
        fs::write(dest.join("sentinel"), b"keep")?;
        let old = snapshot(&dest)?;
        assert!(publish_with(&book, &source, &files(b"new"), &FailPreparation(&book)).is_err());
        assert_eq!(snapshot(&dest)?, old);
        assert!(!book.join(TRANSACTION).exists());
        assert!(!fs::read_dir(&book)?.any(|e| {
            e.is_ok_and(|e| {
                e.file_name()
                    .to_string_lossy()
                    .starts_with(".mdbook-fermata-prepare-")
            })
        }));
        publish(&book, &source, &files(b"new"))?;
        assert_eq!(fs::read(dest.join("sentinel"))?, b"keep");
        Ok(())
    }

    #[test]
    fn test_publish_rename_failure_rolls_back_and_cleanup_failure_commits() -> Result<()> {
        let (root, source, dest) = setup()?;
        let book = root.path().canonicalize()?;
        publish(&book, &source, &files(b"old"))?;
        let old = snapshot(&dest)?;
        for n in [1, 2] {
            assert!(
                publish_with(&book, &source, &files(b"new"), &FailRename(Cell::new(0), n)).is_err()
            );
            assert_eq!(snapshot(&dest)?, old);
            assert!(!book.join(TRANSACTION).exists());
        }
        publish_with(&book, &source, &files(b"new"), &FailCleanup)?;
        assert_eq!(
            fs::read(dest.join("0123456789abcdef0123/page-1.png"))?,
            b"new"
        );
        assert!(book.join(TRANSACTION).join("backup").is_dir());
        publish(&book, &source, &files(b"new"))?;
        assert!(!book.join(TRANSACTION).exists());
        Ok(())
    }

    #[test]
    fn test_recovery_partial_stage_backup_and_cross_source() -> Result<()> {
        let (root, source, dest) = setup()?;
        let book = root.path().canonicalize()?;
        publish(&book, &source, &files(b"old"))?;
        let old = snapshot(&dest)?;
        let owned = inventory(&dest, old.as_ref().context("missing old")?, "src")?;
        let desired = files(b"new");
        let marker = marker_bytes("src", &desired)?;
        let new = planned_snapshot(old.as_ref(), &owned, &desired, &marker)?;
        let tx = book.join(TRANSACTION);
        fs::create_dir(&tx)?;
        fs::write(
            tx.join("state.json"),
            serde_json::to_vec(&json!({
                "format": TX_MAGIC, "source": "src", "old": old, "new": new
            }))?,
        )?;
        write_stage(&tx.join("stage"), &dest, &new, &desired, &marker)?;
        // Simulate an interrupted stage write with a subset of planned files.
        fs::remove_file(tx.join("stage").join(MARKER))?;
        assert!(recover(&tx, &dest, "other", &Filesystem).is_err());
        assert!(tx.join("stage").is_dir());
        fs::rename(&dest, tx.join("backup"))?;
        recover(&tx, &dest, "src", &Filesystem)?;
        assert_eq!(snapshot(&dest)?, old);
        assert!(!tx.exists());
        Ok(())
    }

    #[test]
    fn test_interrupted_preparation_and_modified_stage_are_preserved() -> Result<()> {
        let (root, source, dest) = setup()?;
        let book = root.path().canonicalize()?;
        publish(&book, &source, &files(b"old"))?;
        let old = snapshot(&dest)?;
        // A killed writer may leave a truncated file in its private preparation.
        let orphan = book.join(".mdbook-fermata-prepare-orphan");
        fs::create_dir_all(orphan.join("stage/0123456789abcdef0123"))?;
        fs::write(
            orphan.join("stage/0123456789abcdef0123/page-1.png"),
            b"trunc",
        )?;
        publish(&book, &source, &files(b"new"))?;
        assert_eq!(
            fs::read(orphan.join("stage/0123456789abcdef0123/page-1.png"))?,
            b"trunc"
        );
        let current = snapshot(&dest)?;
        let tx = book.join(TRANSACTION);
        fs::create_dir_all(tx.join("stage/0123456789abcdef0123"))?;
        fs::write(
            tx.join("state.json"),
            serde_json::to_vec(
                &json!({"format": TX_MAGIC, "source": "src", "old": old, "new": current}),
            )?,
        )?;
        let partial = tx.join("stage/0123456789abcdef0123/page-1.png");
        fs::write(&partial, b"trunc")?;
        assert!(recover(&tx, &dest, "src", &Filesystem).is_err());
        assert_eq!(fs::read(partial)?, b"trunc");
        assert_eq!(snapshot(&dest)?, current);
        Ok(())
    }

    #[test]
    fn test_publish_preserves_unowned_and_rejects_modified_or_unmarked() -> Result<()> {
        let (root, source, dest) = setup()?;
        let book = root.path().canonicalize()?;
        fs::create_dir(&dest)?;
        fs::write(dest.join("sentinel"), b"keep")?;
        publish(&book, &source, &Files::new())?;
        assert!(!book.join(LOCK).exists());
        assert!(publish(&book, &source, &files(b"one")).is_err());
        assert_eq!(fs::read(dest.join("sentinel"))?, b"keep");
        fs::remove_file(dest.join("sentinel"))?;
        publish(&book, &source, &files(b"one"))?;
        let folder = dest.join("0123456789abcdef0123");
        fs::write(folder.join("unrelated"), b"reader file")?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(folder.join("unrelated"), fs::Permissions::from_mode(0o640))?;
        }
        publish(&book, &source, &Files::new())?;
        assert_eq!(fs::read(folder.join("unrelated"))?, b"reader file");
        #[cfg(unix)]
        {
            assert_eq!(mode(&fs::metadata(folder.join("unrelated"))?), 0o640);
        }
        publish(&book, &source, &files(b"two"))?;
        fs::write(folder.join("page-1.png"), b"edited")?;
        let before = snapshot(&dest)?;
        assert!(publish(&book, &source, &Files::new()).is_err());
        assert_eq!(snapshot(&dest)?, before);
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn test_publish_rejects_symlinks_and_conflicting_marker() -> Result<()> {
        use std::os::unix::fs::symlink;
        let (root, source, dest) = setup()?;
        let book = root.path().canonicalize()?;
        publish(&book, &source, &files(b"one"))?;
        symlink(root.path(), dest.join("link"))?;
        assert!(publish(&book, &source, &files(b"two")).is_err());
        fs::remove_file(dest.join("link"))?;
        fs::write(dest.join(".MDBOOK-FERMATA.MD"), b"unowned")?;
        assert!(publish(&book, &source, &files(b"two")).is_err());
        assert_eq!(fs::read(dest.join(".MDBOOK-FERMATA.MD"))?, b"unowned");
        Ok(())
    }
}

#[cfg(test)]
mod inventory_tests {
    use super::*;

    #[test]
    fn test_inventory_rejects_forged_entries_and_source_changes() -> Result<()> {
        let root = tempfile::tempdir()?;
        let book = root.path().canonicalize()?;
        let source = book.join("src");
        fs::create_dir(&source)?;
        let desired: Files = [(
            PathBuf::from("0123456789abcdef0123/page-1.png"),
            b"original".to_vec(),
        )]
        .into();
        publish(&book, &source, &desired)?;
        let dest = source.join("fermata-media");
        let marker = dest.join(MARKER);
        let original = fs::read_to_string(&marker)?;
        let hash = digest(b"original");
        for (from, to) in [
            ("0123456789abcdef0123/page-1.png", "../outside"),
            (
                "0123456789abcdef0123/page-1.png",
                "0123456789ABCDEF0123/page-1.png",
            ),
            (
                "0123456789abcdef0123/page-1.png",
                "0123456789abcdef0123/page-0.png",
            ),
            (hash.as_str(), "bad-hash"),
            ("\"source\": \"src\"", "\"source\": \"other\""),
        ] {
            let forged = original.replace(from, to);
            assert_ne!(forged, original);
            fs::write(&marker, forged)?;
            let before = snapshot(&dest)?;
            assert!(publish(&book, &source, &desired).is_err(), "{to}");
            assert_eq!(snapshot(&dest)?, before);
        }
        fs::write(&marker, b"invalid marker")?;
        assert!(publish(&book, &source, &desired).is_err());
        fs::write(&marker, &original)?;
        let file = dest.join("0123456789abcdef0123/page-1.png");
        fs::remove_file(&file)?;
        assert!(publish(&book, &source, &desired).is_err());
        fs::write(&file, b"original")?;
        let collision = dest.join("0123456789abcdef0123/page-2.png");
        fs::write(&collision, b"unowned")?;
        let mut next = desired.clone();
        next.insert(
            PathBuf::from("0123456789abcdef0123/page-2.png"),
            b"new".to_vec(),
        );
        let before = snapshot(&dest)?;
        assert!(publish(&book, &source, &next).is_err());
        assert_eq!(snapshot(&dest)?, before);
        Ok(())
    }
}
