use crate::helpers::drift_behaviors::*;

#[test]
fn history_n_is_at_least_one() {
    let dir = with_history(&[hline(
        "PASS",
        "",
        Some(1),
        "sha256:a",
        "2026-01-01T00:00:01Z",
    )]);
    for extra in [&[][..], &["--stats"], &["--format", "json"]] {
        let (code, out, err) = cmd(dir.path(), &[&["history", "-n", "0"], extra].concat());
        assert_eq!(code, 2, "{extra:?}: {out}{err}");
        assert!(out.is_empty(), "{extra:?}: {out}");
        assert!(
            err.starts_with("error: invalid value '0' for '-n <N>'"),
            "{err}"
        );
    }
    let (code, out, _) = cmd(dir.path(), &["history", "-n", "1"]);
    assert_eq!(code, 0);
    assert!(out.starts_with("✓ PASS"), "{out}");
}
