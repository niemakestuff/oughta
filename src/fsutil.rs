//! Small file helpers.

use std::path::Path;

use crate::error::{Error, Result};

/// Writes `path.tmp`, then renames it over `path` (G17).
pub fn write_atomic(path: &Path, bytes: &[u8]) -> Result<()> {
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(".tmp");
    let tmp = std::path::PathBuf::from(tmp);
    std::fs::write(&tmp, bytes).map_err(|e| Error::io(&tmp, e))?;
    std::fs::rename(&tmp, path).map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        Error::io(path, e)
    })
}

/// `bytes` as text, or the 1-based line of the first byte that isn't UTF-8.
pub fn utf8(bytes: Vec<u8>) -> std::result::Result<String, u64> {
    String::from_utf8(bytes).map_err(|e| {
        let valid = &e.as_bytes()[..e.utf8_error().valid_up_to()];
        1 + valid.iter().filter(|&&b| b == b'\n').count() as u64
    })
}

/// A YAML parser error in plain words, without its position: callers give that once, in front.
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
}
