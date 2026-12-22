//! Normalization, prose hashes and `rig_hash` (sections 3.2, 4.5).

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use ignore::gitignore::Gitignore;
use sha2::{Digest, Sha256};

use crate::project::slash_relative;

/// Trimmed, internal whitespace collapsed to single spaces.
pub fn normalize(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// `sha256:<hex>` of the normalized prose.
pub fn prose(text: &str) -> String {
    hex(Sha256::digest(normalize(text).as_bytes()))
}

fn hex(digest: impl AsRef<[u8]>) -> String {
    let mut s = String::from("sha256:");
    for b in digest.as_ref() {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

pub fn is_hash(text: &str) -> bool {
    text.strip_prefix("sha256:").is_some_and(|h| {
        h.len() == 64
            && h.bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    })
}

/// Decides what the project's own `.gitignore` files ignore, from the project root down.
/// Nothing above the root, no global excludes, no `.git/info/exclude`, no git.
pub struct Ignores {
    root: PathBuf,
    /// Each folder's `.gitignore`, parsed once and shared: a path is checked against every folder
    /// above it.
    cache: Mutex<HashMap<PathBuf, Option<Arc<Gitignore>>>>,
}

impl Ignores {
    pub fn new(root: &Path) -> Ignores {
        Ignores {
            root: root.to_path_buf(),
            cache: Mutex::new(HashMap::new()),
        }
    }

    fn matcher(&self, dir: &Path) -> Option<Arc<Gitignore>> {
        if let Some(m) = self.cache.lock().unwrap().get(dir) {
            return m.clone();
        }
        let file = dir.join(".gitignore");
        let m = if file.is_file() {
            let (gi, _err) = Gitignore::new(&file);
            Some(Arc::new(gi))
        } else {
            None
        };
        self.cache
            .lock()
            .unwrap()
            .insert(dir.to_path_buf(), m.clone());
        m
    }

    /// Whether `path` (under the root) is ignored, itself or through an ignored parent.
    pub fn is_ignored(&self, path: &Path, is_dir: bool) -> bool {
        let Ok(rel) = path.strip_prefix(&self.root) else {
            return false;
        };
        let mut current = self.root.clone();
        let components: Vec<_> = rel.components().collect();
        for (n, c) in components.iter().enumerate() {
            current.push(c);
            let last = n + 1 == components.len();
            if self.matches_self(&current, if last { is_dir } else { true }) {
                return true;
            }
        }
        false
    }

    /// The deepest `.gitignore` with an opinion on this exact path decides.
    fn matches_self(&self, path: &Path, is_dir: bool) -> bool {
        let mut dirs: Vec<&Path> = path
            .ancestors()
            .skip(1)
            .take_while(|d| d.starts_with(&self.root))
            .collect();
        dirs.reverse();
        let mut ignored = false;
        for dir in dirs {
            if let Some(m) = self.matcher(dir) {
                let r = m.matched(path, is_dir);
                if r.is_ignore() {
                    ignored = true;
                } else if r.is_whitelist() {
                    ignored = false;
                }
            }
        }
        ignored
    }
}

/// A file in a hashed set.
#[derive(Debug, Clone)]
pub struct HashedFile {
    pub path: PathBuf,
    /// Relative to the hashing base, with `/`.
    pub rel: String,
    /// False for what isn't a regular file, nor a link to one (a named pipe, socket or device):
    /// it counts by its path, since reading it could wait forever.
    pub read: bool,
}

/// Whether the entry at `path`, of type `file_type`, is read for its contents.
fn readable(path: &Path, file_type: std::fs::FileType) -> bool {
    if file_type.is_symlink() {
        return std::fs::metadata(path).is_ok_and(|m| m.is_file());
    }
    file_type.is_file()
}

/// Files under `dir` that aren't ignored, sorted by relative path (byte order).
/// `Err(path)` names a symlink found in the set, `dir` itself included.
pub fn list_files(
    dir: &Path,
    base: &Path,
    ignores: &Ignores,
) -> std::result::Result<Vec<HashedFile>, PathBuf> {
    if let Ok(meta) = std::fs::symlink_metadata(dir)
        && meta.file_type().is_symlink()
        && !ignores.is_ignored(dir, true)
    {
        return Err(dir.to_path_buf());
    }
    let mut files = Vec::new();
    walk(dir, base, ignores, &mut files)?;
    files.sort_by(|a, b| a.rel.as_bytes().cmp(b.rel.as_bytes()));
    Ok(files)
}

/// Whether [`list_files`] finds anything under `dir`: a file, or a symlink it refuses. A folder
/// holding only ignored files, such as a rig's `state/`, or nothing at all, has none.
pub fn holds_files(dir: &Path, ignores: &Ignores) -> bool {
    if std::fs::symlink_metadata(dir).is_ok_and(|m| m.file_type().is_symlink())
        && !ignores.is_ignored(dir, true)
    {
        return true;
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return false;
    };
    entries.flatten().any(|entry| {
        let Ok(file_type) = entry.file_type() else {
            return false;
        };
        let path = entry.path();
        if ignores.is_ignored(&path, file_type.is_dir()) {
            return false;
        }
        !file_type.is_dir() || holds_files(&path, ignores)
    })
}

fn walk(
    dir: &Path,
    base: &Path,
    ignores: &Ignores,
    out: &mut Vec<HashedFile>,
) -> std::result::Result<(), PathBuf> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Ok(());
    };
    for entry in entries.flatten() {
        let path = entry.path();
        // The entry's own type, as `symlink_metadata` gives it, read with the folder.
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        let is_dir = file_type.is_dir();
        if ignores.is_ignored(&path, is_dir) {
            continue;
        }
        if file_type.is_symlink() {
            return Err(path);
        }
        if is_dir {
            walk(&path, base, ignores, out)?;
        } else {
            out.push(HashedFile {
                rel: slash_relative(&path, base),
                read: readable(&path, file_type),
                path,
            });
        }
    }
    Ok(())
}

/// A running SHA-256 over files: for each, its relative path, a newline, its length after
/// LF normalization, a newline, then its contents with CRLF turned into LF.
#[derive(Clone, Default)]
pub struct FileHasher(Sha256);

impl FileHasher {
    pub fn add(&mut self, file: &HashedFile) -> std::io::Result<()> {
        if file.read {
            self.add_read(file, &read_lf(&file.path)?);
        } else {
            self.0.update(file.rel.as_bytes());
        }
        Ok(())
    }

    /// Adds `file` with `content`, already read with [`read_lf`].
    fn add_read(&mut self, file: &HashedFile, content: &[u8]) {
        self.0.update(file.rel.as_bytes());
        self.0.update(b"\n");
        self.0.update(content.len().to_string().as_bytes());
        self.0.update(b"\n");
        self.0.update(content);
    }

    pub fn finish(self) -> String {
        hex(self.0.finalize())
    }
}

/// The contents of `path` with CRLF turned into LF.
fn read_lf(path: &Path) -> std::io::Result<Vec<u8>> {
    std::fs::read(path).map(|bytes| lf(&bytes))
}

/// The bytes without the `\r` of each CRLF.
fn lf(bytes: &[u8]) -> Vec<u8> {
    let crlf = |i: usize| bytes[i] == b'\r' && bytes.get(i + 1) == Some(&b'\n');
    (0..bytes.len())
        .filter(|&i| !crlf(i))
        .map(|i| bytes[i])
        .collect()
}

/// The files `ctx.list_files` gives for `path`, relative to `root` and checked to stay under it:
/// the files under a folder, recursively, or the file itself, sorted by path (byte order),
/// leaving out `.git` and what the project's `.gitignore` files match, as the hashed set does. A
/// symlink is a file, never followed into. `None` if nothing is at `path`.
pub fn project_files(root: &Path, ignores: &Ignores, path: &Path) -> Option<Vec<HashedFile>> {
    let mut full = root.to_path_buf();
    full.extend(
        path.components()
            .filter(|c| matches!(c, std::path::Component::Normal(_))),
    );
    let meta = std::fs::symlink_metadata(&full).ok()?;
    let mut out = Vec::new();
    let is_dir = meta.file_type().is_dir();
    let in_git = full
        .strip_prefix(root)
        .is_ok_and(|rel| rel.components().any(|c| c.as_os_str() == ".git"));
    if !in_git && !ignores.is_ignored(&full, is_dir) {
        if is_dir {
            walk_project(&full, root, ignores, &mut out);
        } else {
            out.push(HashedFile {
                rel: slash_relative(&full, root),
                read: readable(&full, meta.file_type()),
                path: full,
            });
        }
    }
    out.sort_by(|a, b| a.rel.as_bytes().cmp(b.rel.as_bytes()));
    Some(out)
}

fn walk_project(dir: &Path, root: &Path, ignores: &Ignores, out: &mut Vec<HashedFile>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        if entry.file_name() == ".git" {
            continue;
        }
        let path = entry.path();
        // The entry's own type: a symlink is never followed into.
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        if ignores.is_ignored(&path, file_type.is_dir()) {
            continue;
        }
        if file_type.is_dir() {
            walk_project(&path, root, ignores, out);
        } else {
            out.push(HashedFile {
                rel: slash_relative(&path, root),
                read: readable(&path, file_type),
                path,
            });
        }
    }
}

/// Why [`hash_contents`] gave no digest.
#[derive(Debug)]
pub enum ContentError {
    /// A file couldn't be read: its relative path, and why.
    Unreadable(String, std::io::Error),
    /// The deadline passed.
    OutOfTime,
}

/// `ctx.hash_files`: one `sha256:` digest over `files`, in their order: for each, its relative
/// path, then a digest of its exact bytes, streamed, or, for a symlink that isn't to a file, the
/// path it points to; for anything else that isn't a regular file, only its path. Files are read
/// on all cores, a batch at a time, and reading stops once `deadline` passes.
pub fn hash_contents(
    files: &[HashedFile],
    deadline: std::time::Instant,
) -> Result<String, ContentError> {
    let mut hasher = Sha256::new();
    for batch in files.chunks(BATCH) {
        if std::time::Instant::now() >= deadline {
            return Err(ContentError::OutOfTime);
        }
        let digests = crate::drift::par_map(batch.len(), |k| content_digest(&batch[k], deadline));
        for (f, digest) in batch.iter().zip(digests) {
            hasher.update(f.rel.as_bytes());
            hasher.update(b"\0");
            match digest? {
                Content::Bytes(d) => {
                    hasher.update(b"file\0");
                    hasher.update(d);
                }
                Content::Link(target) => {
                    hasher.update(b"link\0");
                    hasher.update(target.as_encoded_bytes());
                    hasher.update(b"\0");
                }
                Content::Other => hasher.update(b"other\0"),
            }
        }
    }
    Ok(hex(hasher.finalize()))
}

/// What [`hash_contents`] hashes of one file besides its path.
enum Content {
    Bytes([u8; 32]),
    Link(std::ffi::OsString),
    Other,
}

fn content_digest(
    file: &HashedFile,
    deadline: std::time::Instant,
) -> Result<Content, ContentError> {
    use std::io::Read;
    let unreadable = |e| ContentError::Unreadable(file.rel.clone(), e);
    if !file.read {
        return Ok(match std::fs::read_link(&file.path) {
            Ok(target) => Content::Link(target.into_os_string()),
            Err(_) => Content::Other,
        });
    }
    let mut reader = std::fs::File::open(&file.path).map_err(unreadable)?;
    let mut digest = Sha256::new();
    let mut buffer = vec![0u8; 64 * 1024];
    loop {
        let n = match reader.read(&mut buffer) {
            Ok(0) => break,
            Ok(n) => n,
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(unreadable(e)),
        };
        digest.update(&buffer[..n]);
        if std::time::Instant::now() >= deadline {
            return Err(ContentError::OutOfTime);
        }
    }
    Ok(Content::Bytes(digest.finalize().into()))
}

/// G5: one hash over every file in `oughts/` (the spec reads ignored and linked files too), the
/// lock, and the hashed files of `.oughta/rigs/`, `.oughta/shared/` and `.oughta/audits/`, where
/// symlinks count by their path.
pub fn boundary(root: &Path, ignores: &Ignores) -> String {
    let mut files = Vec::new();
    let dot = root.join(".oughta");
    let tops = [
        (root.join("oughts"), None),
        (dot.join("rigs"), Some(ignores)),
        (dot.join("shared"), Some(ignores)),
        (dot.join("audits"), Some(ignores)),
    ];
    for (dir, ignores) in tops {
        // Each entry, a rig folder in `rigs/`, is walked on its own core.
        let entries: Vec<_> = std::fs::read_dir(&dir)
            .into_iter()
            .flatten()
            .flatten()
            .collect();
        let found = crate::drift::par_map(entries.len(), |k| {
            let mut out = Vec::new();
            visit(&entries[k], root, ignores, &mut out);
            out
        });
        files.extend(found.into_iter().flatten());
    }
    let lock = dot.join("oughta.lock");
    if lock.is_file() {
        files.push(HashedFile {
            rel: slash_relative(&lock, root),
            read: true,
            path: lock,
        });
    }
    files.sort_by(|a, b| a.rel.as_bytes().cmp(b.rel.as_bytes()));
    // Read on all cores, a batch at a time so only one batch is held, and hashed in order.
    let mut hasher = FileHasher::default();
    for batch in files.chunks(BATCH) {
        let read = crate::drift::par_map(batch.len(), |k| {
            let f = &batch[k];
            if f.read { read_lf(&f.path).ok() } else { None }
        });
        for (f, content) in batch.iter().zip(read) {
            match content {
                Some(content) => hasher.add_read(f, &content),
                None => hasher.0.update(f.rel.as_bytes()),
            }
        }
    }
    hasher.finish()
}

/// How many files [`boundary`] reads at a time.
const BATCH: usize = 256;

/// Without `ignores` (the spec), links are followed, as the spec loader follows them.
fn walk_all(dir: &Path, base: &Path, ignores: Option<&Ignores>, out: &mut Vec<HashedFile>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        visit(&entry, base, ignores, out);
    }
}

fn visit(
    entry: &std::fs::DirEntry,
    base: &Path,
    ignores: Option<&Ignores>,
    out: &mut Vec<HashedFile>,
) {
    let path = entry.path();
    let Ok(mut file_type) = entry.file_type() else {
        return;
    };
    if ignores.is_none() && file_type.is_symlink() {
        let Ok(target) = std::fs::metadata(&path) else {
            return;
        };
        file_type = target.file_type();
    }
    if ignores.is_some_and(|i| i.is_ignored(&path, file_type.is_dir())) {
        return;
    }
    if file_type.is_dir() {
        walk_all(&path, base, ignores, out);
    } else {
        out.push(HashedFile {
            rel: slash_relative(&path, base),
            read: readable(&path, file_type),
            path,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn state_left_behind_is_no_rig_folder() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let rigs = root.join(".oughta/rigs");
        let write = |rel: &str| {
            let path = rigs.join(rel);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, "x\n").unwrap();
        };
        std::fs::create_dir_all(root.join(".oughta")).unwrap();
        std::fs::write(root.join(".oughta/.gitignore"), "rigs/*/state/\n").unwrap();
        write("state_only/state/last.json");
        write("ignored_only/scratch/out.txt");
        write("ignored_only/.gitignore");
        write("deep/sub/state/x");
        write("deep/sub/sample.txt");
        write("rig/rig.star");
        write("rig/state/last.json");
        std::fs::create_dir_all(rigs.join("empty/nested")).unwrap();
        std::fs::write(rigs.join("ignored_only/.gitignore"), "*\n").unwrap();
        #[cfg_attr(not(unix), allow(unused_mut))]
        let mut cases = vec![
            ("state_only", false),
            ("ignored_only", false),
            ("empty", false),
            ("missing", false),
            ("deep", true),
            ("rig", true),
        ];
        // A symlink in it, or the folder being one, is refused, so it counts.
        #[cfg(unix)]
        {
            std::fs::create_dir_all(rigs.join("link_inside")).unwrap();
            std::os::unix::fs::symlink(rigs.join("rig"), rigs.join("link_inside/l")).unwrap();
            std::os::unix::fs::symlink(rigs.join("empty"), rigs.join("linked")).unwrap();
            cases.extend([("link_inside", true), ("linked", true)]);
        }
        let ignores = Ignores::new(root);
        for (name, expected) in cases {
            let folder = rigs.join(name);
            let listed = list_files(&folder, &root.join(".oughta"), &ignores)
                .map_or(true, |f| !f.is_empty());
            assert_eq!(listed, expected, "{name}: list_files");
            assert_eq!(holds_files(&folder, &ignores), expected, "{name}");
        }
    }

    #[test]
    #[cfg(unix)]
    fn special_files_count_by_their_path() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().to_path_buf();
        for rel in [
            ".oughta/rigs/a",
            ".oughta/shared",
            ".oughta/audits",
            "oughts",
        ] {
            std::fs::create_dir_all(root.join(rel)).unwrap();
        }
        std::fs::write(root.join(".oughta/rigs/a/rig.star"), "X = 1\n").unwrap();
        let pipes = [
            ".oughta/rigs/a/pipe",
            ".oughta/shared/pipe",
            ".oughta/audits/pipe",
        ];
        for rel in pipes {
            let made = std::process::Command::new("mkfifo")
                .arg(root.join(rel))
                .status()
                .unwrap();
            assert!(made.success(), "mkfifo {rel}");
        }
        // Reading a pipe waits for a writer: hash on another thread, and give up waiting.
        let (tx, rx) = std::sync::mpsc::channel();
        let base = root.clone();
        std::thread::spawn(move || {
            let ignores = Ignores::new(&base);
            let whole = boundary(&base, &ignores);
            let mut rig = FileHasher::default();
            let files = list_files(&base.join(".oughta/rigs/a"), &base, &ignores).unwrap();
            for f in &files {
                rig.add(f).unwrap();
            }
            tx.send((whole, files.len())).unwrap();
        });
        let (whole, files) = rx
            .recv_timeout(std::time::Duration::from_secs(20))
            .expect("hashing waited on a named pipe");
        assert_eq!(files, 2);
        // The pipe still counts, by its path: renaming it changes the hash.
        std::fs::rename(root.join(pipes[1]), root.join(".oughta/shared/pipe2")).unwrap();
        assert_ne!(boundary(&root, &Ignores::new(&root)), whole);
    }
}

#[cfg(all(test, rigs))]
#[path = "../.oughta/rigs/boundary_covers_ignored_spec_files/unit.rs"]
mod boundary_covers_ignored_spec_files;

#[cfg(all(test, rigs))]
#[path = "../.oughta/rigs/boundary_follows_spec_links/unit.rs"]
mod boundary_follows_spec_links;

#[cfg(all(test, rigs))]
#[path = "../.oughta/rigs/cloud_files_hash_as_files/unit.rs"]
mod cloud_files_hash_as_files;

#[cfg(all(test, rigs))]
#[path = "../.oughta/rigs/hash_files_fingerprints_contents/unit.rs"]
mod hash_files_fingerprints_contents;

#[cfg(all(test, rigs))]
#[path = "../.oughta/rigs/invalid_gitignore_line_skipped/unit.rs"]
mod invalid_gitignore_line_skipped;

#[cfg(all(test, rigs))]
#[path = "../.oughta/rigs/spec_boundary_skips_ignored_files/unit.rs"]
mod spec_boundary_skips_ignored_files;

#[cfg(all(test, rigs))]
#[path = "../.oughta/rigs/spec_prose_whitespace_collapses/unit.rs"]
mod spec_prose_whitespace_collapses;

#[cfg(all(test, rigs))]
#[path = "../.oughta/rigs/unicode_whitespace_normalized/unit.rs"]
mod unicode_whitespace_normalized;

#[cfg(all(test, rigs))]
#[path = "../.oughta/rigs/spec_prose_hash_golden/unit.rs"]
mod spec_prose_hash_golden;
