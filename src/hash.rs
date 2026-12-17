//! Normalization, prose hashes and `rig_hash` (sections 3.2, 4.5).

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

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
    cache: Mutex<HashMap<PathBuf, Option<Gitignore>>>,
}

impl Ignores {
    pub fn new(root: &Path) -> Ignores {
        Ignores {
            root: root.to_path_buf(),
            cache: Mutex::new(HashMap::new()),
        }
    }

    fn matcher(&self, dir: &Path) -> Option<Gitignore> {
        if let Some(m) = self.cache.lock().unwrap().get(dir) {
            return m.clone();
        }
        let file = dir.join(".gitignore");
        let m = if file.is_file() {
            let (gi, _err) = Gitignore::new(&file);
            Some(gi)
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
}

/// Files under `dir` that aren't ignored, sorted by relative path (byte order).
/// `Err(path)` names a symlink found in the set, `dir` itself included.
pub fn list_files(
    dir: &Path,
    base: &Path,
    ignores: &Ignores,
) -> std::result::Result<Vec<HashedFile>, PathBuf> {
    if let Ok(meta) = std::fs::symlink_metadata(dir)
        && (meta.file_type().is_symlink() || is_reparse_link(&meta))
        && !ignores.is_ignored(dir, true)
    {
        return Err(dir.to_path_buf());
    }
    let mut files = Vec::new();
    walk(dir, base, ignores, &mut files)?;
    files.sort_by(|a, b| a.rel.as_bytes().cmp(b.rel.as_bytes()));
    Ok(files)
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
        let Ok(meta) = std::fs::symlink_metadata(&path) else {
            continue;
        };
        let is_dir = meta.is_dir();
        if ignores.is_ignored(&path, is_dir) {
            continue;
        }
        if meta.file_type().is_symlink() || is_reparse_link(&meta) {
            return Err(path);
        }
        if is_dir {
            walk(&path, base, ignores, out)?;
        } else {
            out.push(HashedFile {
                rel: slash_relative(&path, base),
                path,
            });
        }
    }
    Ok(())
}

#[cfg(windows)]
fn is_reparse_link(meta: &std::fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
    meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
}

#[cfg(not(windows))]
fn is_reparse_link(_meta: &std::fs::Metadata) -> bool {
    false
}

/// A running SHA-256 over files: for each, its relative path, a newline, its length after
/// LF normalization, a newline, then its contents with CRLF turned into LF.
#[derive(Clone, Default)]
pub struct FileHasher(Sha256);

impl FileHasher {
    pub fn add(&mut self, file: &HashedFile) -> std::io::Result<()> {
        let bytes = std::fs::read(&file.path)?;
        let content = lf(&bytes);
        self.0.update(file.rel.as_bytes());
        self.0.update(b"\n");
        self.0.update(content.len().to_string().as_bytes());
        self.0.update(b"\n");
        self.0.update(&content);
        Ok(())
    }

    pub fn finish(self) -> String {
        hex(self.0.finalize())
    }
}

fn lf(bytes: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'\r' && bytes.get(i + 1) == Some(&b'\n') {
            i += 1;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    out
}

/// G5: one hash over every file in `oughts/` (the spec reads ignored and linked files too), the
/// lock, and the hashed files of `.oughta/rigs/`, `.oughta/shared/` and `.oughta/audits/`, where
/// symlinks count by their path.
pub fn boundary(root: &Path, ignores: &Ignores) -> String {
    let mut files = Vec::new();
    let dot = root.join(".oughta");
    walk_all(&root.join("oughts"), root, None, &mut files);
    for dir in [dot.join("rigs"), dot.join("shared"), dot.join("audits")] {
        walk_all(&dir, root, Some(ignores), &mut files);
    }
    let lock = dot.join("oughta.lock");
    if lock.is_file() {
        files.push(HashedFile {
            rel: slash_relative(&lock, root),
            path: lock,
        });
    }
    files.sort_by(|a, b| a.rel.as_bytes().cmp(b.rel.as_bytes()));
    let mut hasher = FileHasher::default();
    for f in &files {
        if hasher.add(f).is_err() {
            hasher.0.update(f.rel.as_bytes());
        }
    }
    hasher.finish()
}

/// Without `ignores` (the spec), links are followed, as the spec loader follows them.
fn walk_all(dir: &Path, base: &Path, ignores: Option<&Ignores>, out: &mut Vec<HashedFile>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let meta = match ignores {
            Some(_) => std::fs::symlink_metadata(&path),
            None => std::fs::metadata(&path),
        };
        let Ok(meta) = meta else {
            continue;
        };
        if ignores.is_some_and(|i| i.is_ignored(&path, meta.is_dir())) {
            continue;
        }
        if meta.is_dir() && !meta.file_type().is_symlink() && !is_reparse_link(&meta) {
            walk_all(&path, base, ignores, out);
        } else {
            out.push(HashedFile {
                rel: slash_relative(&path, base),
                path,
            });
        }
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
    fn golden_prose_hash() {
        assert_eq!(
            prose("always"),
            "sha256:9cdc6c47aa193ae7fdab6c57a88f118e0adbe254c82095d39531f5e5c1314bdd"
        );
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
