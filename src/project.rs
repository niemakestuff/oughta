//! Project root discovery and paths.

use std::path::{Path, PathBuf};

use crate::error::{Error, Result};

pub const IS_RUNNING_VAR: &str = "OUGHTA_IS_RUNNING";

#[derive(Debug, Clone)]
pub struct Project {
    /// Canonical project root.
    pub root: PathBuf,
}

impl Project {
    /// The nearest directory, walking up from `start`, that contains `.oughta/`.
    pub fn find(start: &Path) -> Result<Project> {
        let root = find_root(start).ok_or(Error::NoProject)?;
        Ok(Project { root })
    }

    pub fn oughts_dir(&self) -> PathBuf {
        self.root.join("oughts")
    }
    pub fn dot_dir(&self) -> PathBuf {
        self.root.join(".oughta")
    }
    pub fn lock_file(&self) -> PathBuf {
        self.dot_dir().join("oughta.lock")
    }
    pub fn run_lock_file(&self) -> PathBuf {
        self.dot_dir().join("run.lock")
    }
    pub fn rigs_dir(&self) -> PathBuf {
        self.dot_dir().join("rigs")
    }
    pub fn rig_dir(&self, name: &str) -> PathBuf {
        self.rigs_dir().join(name)
    }
    pub fn state_dir(&self, name: &str) -> PathBuf {
        self.rig_dir(name).join("state")
    }
    pub fn shared_dir(&self) -> PathBuf {
        self.dot_dir().join("shared")
    }
    pub fn audits_dir(&self) -> PathBuf {
        self.dot_dir().join("audits")
    }

    /// G10: `run`, `drill`, `lock` and `init` refuse inside a rig of the same project.
    pub fn refuse_if_nested(&self, command: &'static str) -> Result<()> {
        refuse_if_nested_at(&self.root, command)
    }
}

pub fn refuse_if_nested_at(root: &Path, command: &'static str) -> Result<()> {
    if let Some(value) = std::env::var_os(IS_RUNNING_VAR) {
        let running = canonical(Path::new(&value));
        if same_path(&running, &canonical(root)) {
            return Err(Error::NestedRun(command));
        }
    }
    Ok(())
}

pub fn find_root(start: &Path) -> Option<PathBuf> {
    let start = canonical(start);
    start
        .ancestors()
        .find(|dir| dir.join(".oughta").is_dir())
        .map(Path::to_path_buf)
}

/// Canonicalizes a path without Windows' `\\?\` prefix; falls back to the path as given.
pub fn canonical(path: &Path) -> PathBuf {
    match std::fs::canonicalize(path) {
        Ok(p) => strip_verbatim(p),
        Err(_) => path.to_path_buf(),
    }
}

/// Works on the path itself, not a lossy copy: a name that isn't valid Unicode stays as it is,
/// so the path still names the same file.
fn strip_verbatim(path: PathBuf) -> PathBuf {
    let bytes = path.as_os_str().as_encoded_bytes();
    let (keep, rest) = if let Some(rest) = bytes.strip_prefix(br"\\?\UNC\") {
        (&br"\\"[..], rest)
    } else if let Some(rest) = bytes.strip_prefix(br"\\?\") {
        (&b""[..], rest)
    } else {
        return path;
    };
    let joined = [keep, rest].concat();
    // SAFETY: `rest` is what follows an ASCII prefix of a valid encoded `OsStr`, and `keep` is
    // ASCII, so their concatenation is a valid encoded `OsStr` too.
    PathBuf::from(unsafe { std::ffi::OsString::from_encoded_bytes_unchecked(joined) })
}

/// Path equality, case-insensitive on Windows.
pub fn same_path(a: &Path, b: &Path) -> bool {
    if cfg!(windows) {
        a.to_string_lossy().to_lowercase() == b.to_string_lossy().to_lowercase()
    } else {
        a == b
    }
}

/// A path relative to `base`, with `/` separators.
pub fn slash_relative(path: &Path, base: &Path) -> String {
    let rel = path.strip_prefix(base).unwrap_or(path);
    rel.components()
        .map(|c| c.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join("/")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonical_drops_the_verbatim_prefix() {
        let dir = tempfile::tempdir().unwrap();
        let path = canonical(dir.path());
        assert!(path.is_absolute(), "{path:?}");
        assert!(!path.to_string_lossy().starts_with(r"\\?\"), "{path:?}");
        assert_eq!(
            strip_verbatim(PathBuf::from(r"\\?\C:\work\project")),
            PathBuf::from(r"C:\work\project")
        );
        assert_eq!(
            strip_verbatim(PathBuf::from(r"\\?\UNC\server\share\project")),
            PathBuf::from(r"\\server\share\project")
        );
        // A name that isn't valid Unicode stays as it is.
        #[cfg(windows)]
        {
            use std::os::windows::ffi::OsStringExt;
            let wide = |s: &str| s.encode_utf16().collect::<Vec<u16>>();
            let odd = |prefix: &str| {
                PathBuf::from(std::ffi::OsString::from_wide(
                    &[wide(prefix), vec![u16::from(b'p'), 0xD800]].concat(),
                ))
            };
            assert_eq!(strip_verbatim(odd(r"\\?\C:\")), odd(r"C:\"));
            assert_eq!(strip_verbatim(odd(r"\\?\UNC\s\h\")), odd(r"\\s\h\"));
        }
        #[cfg(unix)]
        {
            use std::os::unix::ffi::OsStrExt;
            let odd = std::ffi::OsStr::from_bytes(b"/p\xff");
            assert_eq!(strip_verbatim(PathBuf::from(odd)), PathBuf::from(odd));
        }
    }
}
