//! Small file helpers.

use std::path::Path;

use crate::error::{Error, Result};

/// Writes `path.tmp`, then renames it over `path` (G17).
pub fn write_atomic(path: &Path, bytes: &[u8]) -> Result<()> {
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(".tmp");
    let tmp = std::path::PathBuf::from(tmp);
    std::fs::write(&tmp, bytes).map_err(|e| Error::io(&tmp, e))?;
    rename(&tmp, path).map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        Error::io(path, e)
    })
}

/// Renames `from` over `to`. On Windows, a program holding `to` open without sharing it for
/// deleting (an editor, a virus scanner) makes the rename fail until it lets go, so a refused
/// rename is tried again for about a second.
fn rename(from: &Path, to: &Path) -> std::io::Result<()> {
    const ACCESS_DENIED: i32 = 5;
    const SHARING_VIOLATION: i32 = 32;
    let mut tries = 0;
    loop {
        match std::fs::rename(from, to) {
            Err(e)
                if cfg!(windows)
                    && tries < 10
                    && matches!(e.raw_os_error(), Some(ACCESS_DENIED | SHARING_VIOLATION)) =>
            {
                tries += 1;
                std::thread::sleep(std::time::Duration::from_millis(100));
            }
            result => return result,
        }
    }
}

/// `bytes` as text, or the 1-based line of the first byte that isn't UTF-8.
pub fn utf8(bytes: Vec<u8>) -> std::result::Result<String, u64> {
    String::from_utf8(bytes).map_err(|e| {
        let valid = &e.as_bytes()[..e.utf8_error().valid_up_to()];
        1 + valid.iter().filter(|&&b| b == b'\n').count() as u64
    })
}

/// The 1-based line of the first merge-conflict marker: a line starting `<<<<<<<`, `=======` or
/// `>>>>>>>`, after any byte order mark.
pub fn conflict_marker_line(text: &str) -> Option<u64> {
    let marker = |l: &str| {
        ["<<<<<<<", "=======", ">>>>>>>"]
            .iter()
            .any(|m| l.starts_with(m))
    };
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    text.lines().position(marker).map(|n| n as u64 + 1)
}

/// Why a YAML file couldn't be read. The spec, the lock and audit logs are all read with
/// [`from_yaml`], so the problems with the file as a whole are worded the same for each.
pub enum YamlError {
    /// A second document, after a `---` line.
    SeveralDocuments { line: u64 },
    /// Maps and lists nested deeper than `levels`.
    TooDeep { line: u64, levels: usize },
    /// Aliases that expand past what oughta reads, or another of the parser's limits.
    TooLarge { line: u64 },
    /// Anything else: not YAML, a repeated key, a field or value the file can't have.
    Invalid(serde_saphyr::Error),
}

impl YamlError {
    /// The 1-based line, or 0 when the parser doesn't say.
    pub fn line(&self) -> u64 {
        match self {
            YamlError::SeveralDocuments { line }
            | YamlError::TooDeep { line, .. }
            | YamlError::TooLarge { line } => *line,
            YamlError::Invalid(e) => line_of(e),
        }
    }

    /// The problem in plain words, without its position: callers give that once, in front.
    /// `file` names the kind of file, as in "a spec file".
    pub fn message(&self, file: &str) -> String {
        match self {
            YamlError::SeveralDocuments { .. } => {
                format!("{file} holds one YAML document; this one has several")
            }
            YamlError::TooDeep { levels, .. } => format!("nested more than {levels} levels deep"),
            YamlError::TooLarge { .. } => "too large to read".to_string(),
            YamlError::Invalid(e) => yaml_message(e),
        }
    }
}

/// Reads one YAML document the way oughta reads every YAML file: booleans only as `true` and
/// `false`, no key twice in a map, one document, and within the parser's limits.
pub fn from_yaml<T: serde::de::DeserializeOwned>(text: &str) -> std::result::Result<T, YamlError> {
    let options = serde_saphyr::options! {
        strict_booleans: true,
        // `.inf` and `.nan` are valid YAML numbers: a field that can't be a number says so,
        // as for any other number, instead of calling the file invalid YAML.
        non_finite_float_policy: serde_saphyr::NonFiniteFloatPolicy::PassThrough,
        duplicate_keys: serde_saphyr::DuplicateKeyPolicy::Error,
    };
    serde_saphyr::from_str_with_options(text, options).map_err(|e| {
        let line = line_of(&e);
        match (e.original_error(), e.budget_breach()) {
            (serde_saphyr::Error::MultipleDocuments { .. }, _) => {
                YamlError::SeveralDocuments { line }
            }
            (_, Some(serde_saphyr::budget::BudgetBreach::Depth { depth })) => YamlError::TooDeep {
                line,
                levels: depth - 1,
            },
            (_, Some(_)) => YamlError::TooLarge { line },
            _ => YamlError::Invalid(e),
        }
    })
}

fn line_of(e: &serde_saphyr::Error) -> u64 {
    e.location().map(|l| l.line()).unwrap_or(0)
}

/// A YAML parser error in plain words, without its position.
pub fn yaml_message(e: &serde_saphyr::Error) -> String {
    use serde_saphyr::MessageFormatter;
    let message = serde_saphyr::UserMessageFormatter.format_message(e);
    message.lines().next().unwrap_or("").to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn failed_rename_leaves_no_temporary_file() {
        let dir = tempfile::tempdir().unwrap();
        // A non-empty folder can't be replaced by a file, on any system.
        let target = dir.path().join("last.json");
        std::fs::create_dir(&target).unwrap();
        std::fs::write(target.join("inside"), "x").unwrap();
        let err = write_atomic(&target, b"new").unwrap_err();
        // It names FILE, not FILE.tmp: FILE is what stays as it was.
        let message = err.to_string();
        assert!(
            message.starts_with(&format!("E0104: {}: ", target.display())),
            "{message}"
        );
        assert!(!message.contains("last.json.tmp"), "{message}");
        assert!(target.join("inside").exists(), "the target stays as it was");
        assert!(
            !dir.path().join("last.json.tmp").exists(),
            "no temporary file left"
        );
    }

    #[test]
    fn rename_waits_for_a_briefly_held_file() {
        // Held the way an editor or a virus scanner may hold it. On Windows that's shared for
        // reading and writing, not for deleting, which a rename over it needs; elsewhere a
        // rename over an open file always works.
        fn hold(path: &std::path::Path) -> std::fs::File {
            let mut options = std::fs::OpenOptions::new();
            options.read(true);
            #[cfg(windows)]
            std::os::windows::fs::OpenOptionsExt::share_mode(&mut options, 1 | 2);
            options.open(path).unwrap()
        }
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("last.json");
        std::fs::write(&target, "old").unwrap();
        let held = hold(&target);
        let release = std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(300));
            drop(held);
        });
        write_atomic(&target, b"new").unwrap();
        release.join().unwrap();
        assert_eq!(std::fs::read_to_string(&target).unwrap(), "new");

        // Held for longer than the retries last: on Windows it fails as any failed rename does.
        let held = hold(&target);
        let result = write_atomic(&target, b"newer");
        drop(held);
        if cfg!(windows) {
            let err = result.unwrap_err();
            assert!(err.to_string().starts_with("E0104: "), "{err}");
            assert_eq!(std::fs::read_to_string(&target).unwrap(), "new");
        } else {
            result.unwrap();
            assert_eq!(std::fs::read_to_string(&target).unwrap(), "newer");
        }
        assert!(!dir.path().join("last.json.tmp").exists());
    }
}
