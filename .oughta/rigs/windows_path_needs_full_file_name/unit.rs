#[cfg(windows)]
use super::unit_helpers::*;
#[cfg(windows)]
use super::*;

// PATHEXT exists only on Windows.
#[cfg(windows)]
#[test]
fn windows_path_needs_full_file_name() {
    let root = tempfile::tempdir().unwrap();
    let file = script(root.path(), "sub/tool", "hi");
    let path = vec![(
        "PATH".to_string(),
        root.path().join("sub").to_string_lossy().into_owned(),
    )];
    // As a path, only the full file name is found; as a name, PATHEXT applies.
    assert_eq!(resolve("sub/tool", &path, root.path()), None);
    assert_eq!(resolve("sub\\tool", &path, root.path()), None);
    assert_eq!(
        resolve(&file, &path, root.path()),
        Some(root.path().join(&file))
    );
    assert!(resolve("tool", &path, root.path()).is_some());
}
