use crate::common;
use common::human;

#[test]
fn help_and_version_flags_work_everywhere() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path();
    for command in ["init", "run", "drill", "status", "lock", "history", "help"] {
        for flag in ["-h", "--help"] {
            let (code, out) = human(p, &[command, flag]);
            assert_eq!(code, 0, "{command} {flag}: {out}");
            assert!(out.contains("Usage: oughta"), "{command} {flag}: {out}");
        }
    }
    for flag in ["--version", "-V"] {
        let (code, out) = human(p, &[flag]);
        assert_eq!(code, 0);
        assert_eq!(out, format!("oughta {}\n", env!("CARGO_PKG_VERSION")));
    }
    assert!(!p.join(".oughta").exists(), "nothing created");
}
