#[cfg(windows)]
use super::unit_helpers::*;
#[cfg(windows)]
use super::*;

// PATHEXT exists only on Windows.
#[cfg(windows)]
#[test]
fn pathext_defaults_when_unset() {
    let dir = tempfile::tempdir().unwrap();
    let file = script(dir.path(), "tool", "hi");
    let path = vec![(
        "PATH".to_string(),
        dir.path().to_string_lossy().into_owned(),
    )];
    let found = resolve("tool", &path, dir.path()).expect("found through .CMD");
    // Windows file names are case-insensitive: it's found as `tool.CMD`.
    let expected = dir.path().join(file);
    assert!(
        found
            .to_string_lossy()
            .eq_ignore_ascii_case(&expected.to_string_lossy()),
        "{found:?}"
    );
    let mut only_exe = path.clone();
    only_exe.push(("PATHEXT".into(), ".EXE".into()));
    assert_eq!(resolve("tool", &only_exe, dir.path()), None);
    // Each default extension finds its file, and no other extension does.
    for (env, ext, found) in default_extensions_found("") {
        assert_eq!(found, ext != "js", "PATHEXT {env:?}: tool.{ext}");
    }
}
