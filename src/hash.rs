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
    fn normalization_collapses_whitespace() {
        assert_eq!(normalize("  a \n\t b  c\n"), "a b c");
        assert_eq!(prose("a  b"), prose("a\nb"));
        assert_ne!(prose("a b"), prose("ab"));
        assert!(is_hash(&prose("x")));
        assert!(!is_hash("sha256:XYZ"));
    }

    #[test]
    fn unicode_whitespace_normalized() {
        // A no-break space and an ideographic space are whitespace; a zero-width space isn't.
        assert_eq!(normalize("\u{a0}a\u{a0}b\u{3000}c\u{3000}"), "a b c");
        assert_eq!(prose("a\u{a0}b"), prose("a b"));
        assert_eq!(prose("a\u{3000}b"), prose("a b"));
        assert_ne!(prose("a\u{200b}b"), prose("a b"));
        assert_ne!(prose("a\u{200b}b"), prose("ab"));
    }

    #[test]
    fn invalid_gitignore_line_skipped() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let rig = root.join(".oughta/rigs/a");
        std::fs::create_dir_all(&rig).unwrap();
        std::fs::write(rig.join(".gitignore"), "a[\n{a\nnotes.txt\n").unwrap();
        std::fs::write(rig.join("rig.star"), "X = 1\n").unwrap();
        std::fs::write(rig.join("notes.txt"), "scratch\n").unwrap();
        let ignores = Ignores::new(root);
        assert!(ignores.is_ignored(&rig.join("notes.txt"), false));
        assert!(!ignores.is_ignored(&rig.join("rig.star"), false));
        let files = list_files(&rig, &root.join(".oughta"), &ignores).unwrap();
        let rels: Vec<&str> = files.iter().map(|f| f.rel.as_str()).collect();
        assert_eq!(rels, ["rigs/a/.gitignore", "rigs/a/rig.star"]);
    }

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
        write("deep/sub/fixture.txt");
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
    fn golden_prose_hash() {
        assert_eq!(
            prose("always"),
            "sha256:9cdc6c47aa193ae7fdab6c57a88f118e0adbe254c82095d39531f5e5c1314bdd"
        );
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

    #[test]
    fn boundary_skips_ignored_and_outside_files() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let write = |rel: &str, text: &str| {
            let path = root.join(rel);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        };
        write("oughts/a.yaml", "intent: x\nwhen: always\n");
        write(".oughta/.gitignore", "rigs/*/state/\nrun.lock\n");
        write(".oughta/oughta.lock", "version: 1\noughts: {}\n");
        write(".oughta/rigs/a/rig.star", "X = 1\n");
        write(".oughta/rigs/a/.gitignore", "scratch/\n");
        write(".oughta/shared/s.star", "S = 1\n");
        write(".oughta/audits/20261217T084700Z-k3f9.yaml", "x: 1\n");
        let hash = || boundary(root, &Ignores::new(root));
        let before = hash();
        // A reading may write these without changing the boundary.
        for rel in [
            ".oughta/rigs/a/state/last.json",
            ".oughta/rigs/a/scratch/out.txt",
            ".oughta/run.lock",
            ".oughta/oughta.lock.tmp",
            "src/main.rs",
            "target/debug/x",
        ] {
            write(rel, "written by a reading\n");
            assert_eq!(hash(), before, "{rel}");
        }
        // Everything else in the boundary changes it.
        for rel in [
            "oughts/a.yaml",
            "oughts/new.yaml",
            ".oughta/oughta.lock",
            ".oughta/rigs/a/rig.star",
            ".oughta/rigs/a/notes.txt",
            ".oughta/shared/s.star",
            ".oughta/audits/20261217T084700Z-k3f9.yaml",
        ] {
            let current = hash();
            write(rel, "changed by a reading\n");
            assert_ne!(hash(), current, "{rel}");
        }
    }

    #[test]
    fn boundary_hashes_every_file_in_path_order() {
        // Enough files that they're read in several batches, each on several threads.
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let mut expected: Vec<(String, Vec<u8>)> = Vec::new();
        let mut put = |rel: String, bytes: Vec<u8>, hashed: bool| {
            let path = root.join(&rel);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(&path, &bytes).unwrap();
            if hashed {
                expected.push((rel, bytes));
            }
        };
        put(
            ".oughta/.gitignore".into(),
            b"rigs/*/state/\n".to_vec(),
            false,
        );
        put(
            ".oughta/oughta.lock".into(),
            b"version: 1\r\n".to_vec(),
            true,
        );
        for i in 0..1500 {
            let text = format!("X = {i}\r\nY = \"{}\"\n", "\r".repeat(i % 3));
            put(
                format!(".oughta/rigs/r{i}/rig.star"),
                text.into_bytes(),
                true,
            );
            put(
                format!(".oughta/rigs/r{i}/state/last.json"),
                b"{}".to_vec(),
                false,
            );
        }
        put(
            ".oughta/shared/a/b.star".into(),
            b"B = 1\r\r\n".to_vec(),
            true,
        );
        put(".oughta/audits/x.yaml".into(), b"x: 1\n".to_vec(), true);
        put("oughts/a.yaml".into(), b"intent: x\r\n".to_vec(), true);
        put("oughts/sub/b.yaml".into(), Vec::new(), true);
        expected.sort_by(|a, b| a.0.as_bytes().cmp(b.0.as_bytes()));
        let mut sha = Sha256::new();
        for (rel, bytes) in &expected {
            let content = String::from_utf8(bytes.clone())
                .unwrap()
                .replace("\r\n", "\n");
            sha.update(format!("{rel}\n{}\n{content}", content.len()));
        }
        assert_eq!(boundary(root, &Ignores::new(root)), hex(sha.finalize()));
    }

    #[test]
    fn boundary_follows_spec_links() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("project");
        let elsewhere = dir.path().join("elsewhere");
        std::fs::create_dir_all(root.join("oughts")).unwrap();
        std::fs::create_dir_all(&elsewhere).unwrap();
        std::fs::write(elsewhere.join("b.yaml"), "intent: x\nwhen: always\n").unwrap();
        // A junction on Windows, a symlink elsewhere: neither needs extra rights.
        let link = root.join("oughts").join("linked");
        #[cfg(windows)]
        let made = std::process::Command::new("cmd")
            .args(["/C", "mklink", "/J"])
            .arg(&link)
            .arg(&elsewhere)
            .output()
            .is_ok_and(|o| o.status.success());
        #[cfg(unix)]
        let made = std::os::unix::fs::symlink(&elsewhere, &link).is_ok();
        if !made {
            eprintln!("directory links unavailable here; skipped");
            return;
        }
        let hash = || boundary(&root, &Ignores::new(&root));
        // The spec reads b.yaml through the link, so a reading can't change it unseen.
        let before = hash();
        std::fs::write(elsewhere.join("b.yaml"), "intent: y\nwhen: always\n").unwrap();
        assert_ne!(hash(), before);
        let before = hash();
        std::fs::write(elsewhere.join("c.yaml"), "intent: z\nwhen: always\n").unwrap();
        assert_ne!(hash(), before);
    }

    // Cloud files exist only on Windows.
    #[cfg(windows)]
    #[test]
    fn cloud_files_hash_as_files() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let rigs = root.join(".oughta").join("rigs");
        std::fs::create_dir_all(rigs.join("a")).unwrap();
        std::fs::write(rigs.join("a").join("rig.star"), "X = 1\n").unwrap();
        let ignores = Ignores::new(root);
        let before = list_files(&rigs.join("a"), &root.join(".oughta"), &ignores).unwrap();
        let before_boundary = boundary(root, &ignores);
        // A file OneDrive or another sync app keeps is a reparse point, but not a link.
        let Some(_cloud) =
            cloud::Root::new(&rigs, &[&rigs.join("a"), &rigs.join("a").join("rig.star")])
        else {
            eprintln!("cloud files unavailable here; skipped");
            return;
        };
        let after = list_files(&rigs.join("a"), &root.join(".oughta"), &ignores).unwrap();
        let rels = |f: &[HashedFile]| f.iter().map(|f| f.rel.clone()).collect::<Vec<_>>();
        assert_eq!(rels(&after), rels(&before));
        assert_eq!(boundary(root, &ignores), before_boundary);
    }

    /// Turns files into cloud files, as a sync app does, and shows them as such to this process.
    #[cfg(windows)]
    mod cloud {
        use std::os::windows::ffi::OsStrExt;
        use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
        use std::os::windows::io::AsRawHandle;
        use std::path::{Path, PathBuf};

        use windows_sys::Win32::Storage::CloudFilters::*;

        #[link(name = "ntdll")]
        unsafe extern "system" {
            fn RtlSetProcessPlaceholderCompatibilityMode(mode: i8) -> i8;
        }

        fn wide(p: &Path) -> Vec<u16> {
            p.as_os_str().encode_wide().chain([0]).collect()
        }

        pub struct Root(PathBuf);

        impl Root {
            /// Registers `root` as a sync root and makes each of `paths` a cloud file in sync.
            pub fn new(root: &Path, paths: &[&Path]) -> Option<Root> {
                let name = wide(Path::new("oughta tests"));
                let version = wide(Path::new("1"));
                let id = b"oughta";
                let registration = CF_SYNC_REGISTRATION {
                    StructSize: size_of::<CF_SYNC_REGISTRATION>() as u32,
                    ProviderName: name.as_ptr(),
                    ProviderVersion: version.as_ptr(),
                    SyncRootIdentity: id.as_ptr().cast(),
                    SyncRootIdentityLength: id.len() as u32,
                    ProviderId: windows_sys::core::GUID::from_u128(
                        0x6f75_6768_7461_0000_0000_0000_0000_0001,
                    ),
                    ..Default::default()
                };
                let mut policies: CF_SYNC_POLICIES = unsafe { std::mem::zeroed() };
                policies.StructSize = size_of::<CF_SYNC_POLICIES>() as u32;
                policies.Hydration.Primary = CF_HYDRATION_POLICY_FULL;
                policies.Population.Primary = CF_POPULATION_POLICY_ALWAYS_FULL;
                let registered = unsafe {
                    CfRegisterSyncRoot(
                        wide(root).as_ptr(),
                        &registration,
                        &policies,
                        CF_REGISTER_FLAG_NONE,
                    )
                };
                if registered != 0 {
                    return None;
                }
                let guard = Root(root.to_path_buf());
                for path in paths {
                    const FILE_FLAG_BACKUP_SEMANTICS: u32 = 0x0200_0000;
                    let file = std::fs::OpenOptions::new()
                        .read(true)
                        .write(true)
                        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS)
                        .open(path)
                        .ok()?;
                    let converted = unsafe {
                        CfConvertToPlaceholder(
                            file.as_raw_handle() as _,
                            b"x".as_ptr().cast(),
                            1,
                            CF_CONVERT_FLAG_MARK_IN_SYNC,
                            std::ptr::null_mut(),
                            std::ptr::null_mut(),
                        )
                    };
                    if converted != 0 {
                        return None;
                    }
                }
                // Most programs see cloud files as reparse points; make sure this one does.
                unsafe { RtlSetProcessPlaceholderCompatibilityMode(2) };
                const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
                for path in paths {
                    let meta = std::fs::symlink_metadata(path).unwrap();
                    assert_ne!(meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT, 0);
                }
                Some(guard)
            }
        }

        impl Drop for Root {
            fn drop(&mut self) {
                unsafe { CfUnregisterSyncRoot(wide(&self.0).as_ptr()) };
            }
        }
    }

    #[test]
    fn boundary_covers_ignored_spec_files() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        std::fs::create_dir_all(root.join("oughts")).unwrap();
        std::fs::write(
            root.join(".gitignore"),
            "local.yaml
notes/
",
        )
        .unwrap();
        std::fs::write(
            root.join("oughts/a.yaml"),
            "intent: x
when: always
",
        )
        .unwrap();
        let hash = || boundary(root, &Ignores::new(root));
        // The spec reads every .yaml file under oughts/, so a reading can't change one unseen.
        for rel in ["oughts/local.yaml", "oughts/notes/b.yaml"] {
            let before = hash();
            let path = root.join(rel);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(
                path,
                "intent: y
when: always
",
            )
            .unwrap();
            assert_ne!(hash(), before, "{rel}");
        }
    }
}
