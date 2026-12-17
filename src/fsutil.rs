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
        assert!(err.to_string().starts_with("E0104: "), "{err}");
        assert!(target.join("inside").exists(), "the target stays as it was");
        assert!(
            !dir.path().join("last.json.tmp").exists(),
            "no temporary file left"
        );
    }
}
