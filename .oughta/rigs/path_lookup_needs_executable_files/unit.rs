#[cfg(unix)]
use super::unit_helpers::*;
#[cfg(unix)]
use super::*;

// Windows has no executable bit; PATHEXT decides.
#[cfg(unix)]
#[test]
fn path_lookup_needs_executable_files() {
    let dir = tempfile::tempdir().unwrap();
    script(dir.path(), "tool", "hi");
    std::fs::write(dir.path().join("plain"), "echo hi\n").unwrap();
    let path = vec![(
        "PATH".to_string(),
        dir.path().to_string_lossy().into_owned(),
    )];
    assert_eq!(
        resolve("tool", &path, dir.path()),
        Some(dir.path().join("tool"))
    );
    assert_eq!(resolve("plain", &path, dir.path()), None);
}
