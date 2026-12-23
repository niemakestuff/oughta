//! Project root discovery and paths.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use crate::error::{Error, Result};

pub const IS_RUNNING_VAR: &str = "OUGHTA_IS_RUNNING";

/// The root of the project this command works on, once known.
static ROOT: OnceLock<PathBuf> = OnceLock::new();

#[derive(Debug, Clone)]
pub struct Project {
    /// Canonical project root.
    pub root: PathBuf,
}

impl Project {
    /// The nearest directory, walking up from `start`, that contains `.oughta/`.
    pub fn find(start: &Path) -> Result<Project> {
        let root = find_root(start).ok_or(Error::NoProject)?;
        Ok(Project::at(root))
    }

    /// The project at `root` (canonical), the one this command works on: from now on, file
    /// errors (E0104) name its files from its root.
    pub fn at(root: PathBuf) -> Project {
        let _ = ROOT.set(root.clone());
        Project { root }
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
    pub fn run_guard_file(&self) -> PathBuf {
        self.dot_dir().join("run.guard")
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

/// How a file error names `path`: from the project root with `/` between names, like every
/// other error, or as given (absolute, for a file) when it's outside the project or no project
/// is known yet.
pub fn shown_path(path: &Path) -> String {
    shown_from(path, ROOT.get().map(PathBuf::as_path))
}

fn shown_from(path: &Path, root: Option<&Path>) -> String {
    match root {
        Some(root) if path == root => ".".to_string(),
        Some(root) if path.starts_with(root) => slash_relative(path, root),
        _ => path.display().to_string(),
    }
}

#[cfg(all(test, rigs))]
#[path = "../.oughta/rigs/file_errors_name_the_file/unit.rs"]
mod file_errors_name_the_file;

#[cfg(all(test, rigs))]
#[path = "../.oughta/rigs/spec_paths_never_verbatim/unit.rs"]
mod spec_paths_never_verbatim;
