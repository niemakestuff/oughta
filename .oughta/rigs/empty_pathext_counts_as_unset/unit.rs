#[cfg(windows)]
use super::unit_helpers::*;
#[cfg(windows)]
use super::*;

// PATHEXT exists only on Windows.
#[cfg(windows)]
#[test]
fn empty_pathext_counts_as_unset() {
    let dir = tempfile::tempdir().unwrap();
    script(dir.path(), "tool", "hi");
    for empty in ["", ";"] {
        let env = vec![
            (
                "PATH".to_string(),
                dir.path().to_string_lossy().into_owned(),
            ),
            ("PATHEXT".to_string(), empty.to_string()),
        ];
        assert!(resolve("tool", &env, dir.path()).is_some(), "{empty:?}");
        assert!(resolve("tool.cmd", &env, dir.path()).is_some(), "{empty:?}");
    }
    // With an empty list, each default extension finds its file, and no other extension does.
    for (env, ext, found) in default_extensions_found(";") {
        assert_eq!(found, ext != "js", "PATHEXT {env:?}: tool.{ext}");
    }
}
