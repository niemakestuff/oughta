use super::unit_helpers::*;
use super::*;

#[test]
fn path_searched_in_order() {
    let first = tempfile::tempdir().unwrap();
    let second = tempfile::tempdir().unwrap();
    script(first.path(), "tool", "first");
    script(second.path(), "tool", "second");
    let both = std::env::join_paths([first.path(), second.path()]).unwrap();
    let out = run_in(first.path(), &["tool"], Some(Path::new(&both)), 10000).unwrap();
    assert_eq!(out.standard_output.trim(), "first");
    let both = std::env::join_paths([second.path(), first.path()]).unwrap();
    let out = run_in(first.path(), &["tool"], Some(Path::new(&both)), 10000).unwrap();
    assert_eq!(out.standard_output.trim(), "second");
    if cfg!(windows) {
        // Within a directory, the extensions are tried in PATHEXT's order.
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("tool.bat"), "@echo bat\r\n").unwrap();
        std::fs::write(dir.path().join("tool.cmd"), "@echo cmd\r\n").unwrap();
        let mut env = vec![(
            "PATH".to_string(),
            dir.path().to_string_lossy().into_owned(),
        )];
        let found = |env: &[(String, String)]| {
            resolve("tool", env, dir.path())
                .and_then(|p| p.extension().map(|e| e.to_string_lossy().to_lowercase()))
        };
        assert_eq!(found(&env).as_deref(), Some("bat"));
        env.push(("PATHEXT".into(), ".CMD;.BAT".into()));
        assert_eq!(found(&env).as_deref(), Some("cmd"));
    }
}
