//! The one error enum. Every variant carries its stable code (section 13.3); `oughta help CODE`
//! prints the long explanation from `docs/errors/CODE.md`. Every error exits 2.

use std::path::PathBuf;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(
        "E0101: no oughta project here: no `.oughta/` in this directory or any parent. Run `oughta init` to create one"
    )]
    NoProject,
    #[error("E0102: `{0}` is not an ought in the spec. Run `oughta status` to list the oughts")]
    UnknownTarget(String),
    #[error(
        "E0103: `oughta {0}` refuses to run inside a rig of the same project (OUGHTA_IS_RUNNING names this project). Load the rig with `load(\"rig:NAME\", ...)` instead"
    )]
    NestedRun(&'static str),
    #[error("E0104: {path}: {message}")]
    Io { path: PathBuf, message: String },
    #[error("E0105: unknown help topic `{0}`. Run `oughta help` to list the topics")]
    UnknownTopic(String),
    #[error(
        "E0106: --drift {0} is not allowed here: there's nothing valid to run. Allowed: MISSING, STALE, MODIFIED"
    )]
    DriftNotRunnable(&'static str),

    #[error(
        "E0801: already inside the oughta project at `{0}`; a nested project would take over commands run from this folder. Create it from a terminal, where `oughta init` asks first"
    )]
    InitNested(String),
}

impl Error {
    /// The stable code, for example `E0101`.
    pub fn code(&self) -> String {
        self.to_string()[..5].to_string()
    }

    pub fn io(path: impl Into<PathBuf>, error: impl std::fmt::Display) -> Error {
        Error::Io {
            path: path.into(),
            message: error.to_string(),
        }
    }
}

pub type Result<T> = std::result::Result<T, Error>;

#[cfg(test)]
mod tests {
    /// Every error code used in the source has a `help` page, and every page has a code.
    #[test]
    fn every_error_code_has_a_help_page() {
        let mut used = std::collections::BTreeSet::new();
        for entry in walk(std::path::Path::new(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/src"
        ))) {
            let text = std::fs::read_to_string(&entry).unwrap();
            let bytes = text.as_bytes();
            for i in 0..bytes.len().saturating_sub(5) {
                if bytes[i] == b'"'
                    && bytes[i + 1] == b'E'
                    && bytes[i + 2..i + 6].iter().all(u8::is_ascii_digit)
                    && bytes[i + 6] == b':'
                {
                    used.insert(text[i + 1..i + 6].to_string());
                }
            }
        }
        let pages: std::collections::BTreeSet<String> =
            crate::help::error_codes().into_iter().collect();
        let missing: Vec<_> = used.difference(&pages).collect();
        assert!(missing.is_empty(), "codes without a help page: {missing:?}");
        let unused: Vec<_> = pages.difference(&used).collect();
        assert!(unused.is_empty(), "help pages for unused codes: {unused:?}");
    }

    fn walk(dir: &std::path::Path) -> Vec<std::path::PathBuf> {
        let mut files = Vec::new();
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                files.extend(walk(&path));
            } else if path.extension().is_some_and(|e| e == "rs") {
                files.push(path);
            }
        }
        files
    }
}
