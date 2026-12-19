use crate::common;
use crate::helpers::layout::*;
use common::{drift_of, lock, oughta, read, write};

#[test]
fn state_stays_in_the_rig_folder() {
    let dir = common::project();
    let p = dir.path();
    write(p, "oughts/t.yaml", SPEC);
    write(
        p,
        ".oughta/rigs/x/rig.star",
        "def probe(ctx: ProbeContext[int]) -> Verdict:\n    print(\"hello\")\n    ctx.write_store(1)\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().set_probe(probe)\n",
    );
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    let before = files(p);
    oughta(p).arg("run").assert().success();
    let after = files(p);
    let mut changed: Vec<&String> = after
        .keys()
        .filter(|k| before.get(*k) != after.get(*k))
        .collect();
    changed.extend(before.keys().filter(|k| !after.contains_key(*k)));
    for path in &changed {
        assert!(
            path.starts_with(".oughta/rigs/x/state/") || *path == ".oughta/run.lock",
            "a run changed {path}"
        );
    }
    for name in ["history.jsonl", "last.json", "last.output", "store.json"] {
        assert!(
            after.contains_key(&format!(".oughta/rigs/x/state/{name}")),
            "{name} missing: {changed:?}"
        );
    }
    assert_eq!(read(p, ".oughta/rigs/x/state/last.output").trim(), "hello");
    assert_eq!(drift_of(p, "x"), "OK");
}
