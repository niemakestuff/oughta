use crate::common;
use crate::helpers::hashing_and_lock_reports::*;
use common::{status_json, write};

#[test]
fn history_includes_wip_oughts() {
    let dir = locked(&[("one", "First."), ("two", "Second.")]);
    let p = dir.path();
    let (code, _, _) = run(p, &["run"]);
    assert_eq!(code, 0);
    write(
        p,
        "oughts/top.yaml",
        "intent: Top.\none:\n  intent: First.\n  checked: always\n  wip: true\ntwo:\n  intent: Second.\n  checked: always\n",
    );
    assert_eq!(status_json(p)["one"]["drift"], "WIP");
    for target in [&["one"][..], &["top"][..], &[][..]] {
        let mut args = vec!["history"];
        args.extend(target);
        let (code, out, err) = run(p, &args);
        assert_eq!(code, 0, "{err}");
        assert!(
            out.lines().any(|l| l.starts_with("✓ PASS     one ")),
            "{target:?}: {out}"
        );
    }
}
