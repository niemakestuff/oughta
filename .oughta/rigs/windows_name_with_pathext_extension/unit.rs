#[cfg(windows)]
use super::unit_helpers::*;
#[cfg(windows)]
use super::*;

// PATHEXT exists only on Windows.
#[cfg(windows)]
#[test]
fn windows_name_with_pathext_extension() {
    let dir = tempfile::tempdir().unwrap();
    let file = script(dir.path(), "tool", "hi");
    std::fs::write(dir.path().join("data.txt"), "data\n").unwrap();
    let path = vec![(
        "PATH".to_string(),
        dir.path().to_string_lossy().into_owned(),
    )];
    assert_eq!(
        resolve(&file, &path, dir.path()),
        Some(dir.path().join(&file))
    );
    let upper = file.to_uppercase();
    assert_eq!(
        resolve(&upper, &path, dir.path()),
        Some(dir.path().join(&upper))
    );
    assert_eq!(resolve("data.txt", &path, dir.path()), None);
    let out = run_in(dir.path(), &[&file], Some(dir.path()), 10000).unwrap();
    assert_eq!(out.standard_output.trim(), "hi");
}
