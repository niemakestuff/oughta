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
    // `.inf` and `.nan` are valid YAML numbers: a field that can't be a number says so, as for
    // any other number, instead of calling the file invalid YAML.
    read_yaml(
        text,
        yaml_options(serde_saphyr::NonFiniteFloatPolicy::PassThrough),
    )
}

/// Reads one YAML document as [`from_yaml`] does, as the JSON value it holds. What JSON has no
/// form for is an error rather than something else: `.inf` and `.nan` (`null` otherwise), and a
/// tag of an application's own, such as `!Ref` (dropped otherwise). A number with a leading zero,
/// such as `0644`, which YAML 1.1 reads as octal and YAML 1.2 as decimal, is the text as written.
pub fn yaml_as_json(text: &str) -> std::result::Result<serde_json::Value, YamlError> {
    let mut options = yaml_options(serde_saphyr::NonFiniteFloatPolicy::Reject);
    options.reject_unsupported_tags = true;
    options.leading_zero_numbers_as_strings = true;
    read_yaml(text, options)
}

fn yaml_options(non_finite: serde_saphyr::NonFiniteFloatPolicy) -> serde_saphyr::Options {
    serde_saphyr::options! {
        strict_booleans: true,
        non_finite_float_policy: non_finite,
        duplicate_keys: serde_saphyr::DuplicateKeyPolicy::Error,
    }
}

fn read_yaml<T: serde::de::DeserializeOwned>(
    text: &str,
    options: serde_saphyr::Options,
) -> std::result::Result<T, YamlError> {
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

#[cfg(all(test, rigs))]
#[path = "../.oughta/rigs/failed_rename_leaves_no_temporary_file/unit.rs"]
mod failed_rename_leaves_no_temporary_file;
