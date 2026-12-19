use crate::common;
use common::{lock, oughta, read, write};
use serde_json::Value;

#[test]
fn meta_ought_calls_another_rig_on_a_copy() {
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/t.yaml",
        "intent: t\nx:\n  intent: X.\n  when: always\nmeta:\n  intent: M.\n  when: always\n",
    );
    write(
        p,
        ".oughta/rigs/x/rig.star",
        "def probe(ctx: ProbeContext) -> Verdict:\n    r = ctx.read_file(\"subject.txt\")\n    if r.is_ok and r.value.strip() == \"good\":\n        return Verdict.Pass\n    return Verdict.Fail(\"subject is bad\")\n\ndef main() -> Rig:\n    return Rig().set_probe(probe)\n",
    );
    write(p, "subject.txt", "good\n");
    let mutated = tempfile::tempdir().unwrap();
    std::fs::write(mutated.path().join("subject.txt"), "bad\n").unwrap();
    let meta = "load(\"rig:x\", other = \"probe\")\n\ndef probe(ctx: ProbeContext, OUGHTA_COPY: str) -> Verdict:\n    v = other(ctx.create_context_for_rig(\"x\", subject_root = OUGHTA_COPY))\n    if v.kind == Verdict.Fail:\n        return Verdict.Pass\n    return Verdict.Fail(\"x's probe didn't catch the mutation\")\n\ndef main() -> Rig:\n    return Rig().set_probe(probe)\n".to_string();
    write(p, ".oughta/rigs/meta/rig.star", &meta);
    assert_eq!(lock(p, &[]).0, 0);
    let out = oughta(p)
        .args(["run", "meta", "--format", "json"])
        .env("OUGHTA_COPY", mutated.path())
        .output()
        .unwrap();
    let v: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["oughts"][0]["verdict"], "PASS", "{v}");
    assert!(
        !p.join(".oughta/rigs/x/state/last.json").exists(),
        "nothing recorded for x"
    );
    // Editing the loaded rig makes the loading rig MODIFIED too.
    write(
        p,
        ".oughta/rigs/x/rig.star",
        &format!("{}# edit\n", read(p, ".oughta/rigs/x/rig.star")),
    );
    assert_eq!(common::drift_of(p, "meta"), "MODIFIED");
    // A drifted target gives ERROR naming its drift.
    lock(p, &["meta"]);
    let out = oughta(p)
        .args(["run", "meta", "--format", "json"])
        .env("OUGHTA_COPY", mutated.path())
        .output()
        .unwrap();
    let v: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["oughts"][0]["verdict"], "ERROR");
    assert!(
        v["oughts"][0]["reason"]
            .as_str()
            .unwrap()
            .contains("MODIFIED"),
        "{v}"
    );
    // Loading a name that isn't a concrete ought is BROKEN.
    write(
        p,
        ".oughta/rigs/meta/rig.star",
        &meta.replace("rig:x", "rig:t"),
    );
    assert_eq!(common::drift_of(p, "meta"), "BROKEN");
}

#[test]
fn created_context_reads_the_target_store_read_only() {
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/t.yaml",
        "intent: t\nx:\n  intent: X.\n  when: always\nmeta:\n  intent: M.\n  when: always\n",
    );
    write(
        p,
        ".oughta/rigs/x/rig.star",
        "def probe(ctx: ProbeContext[int]) -> Verdict:\n    ctx.write_store(5)\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().set_probe(probe)\n",
    );
    let env = if cfg!(windows) {
        "[\"cmd\", \"/c\", \"set\"]"
    } else {
        "[\"env\"]"
    };
    write(
        p,
        ".oughta/rigs/meta/rig.star",
        &format!(
            "def probe(ctx: ProbeContext, OUGHTA_FOO: str) -> Verdict:\n    c = ctx.create_context_for_rig(\"x\")\n    before = c.read_store()\n    c.write_store(9)\n    out = c.run_command({env}).value.standard_output\n    return Verdict.Fail(\"%s %s %s %s\" % (c.ought_name, before, c.read_store(), \"OUGHTA_FOO\" in out))\n\ndef main() -> Rig:\n    return Rig().set_probe(probe)\n"
        ),
    );
    assert_eq!(lock(p, &[]).0, 0);
    oughta(p).args(["run", "x"]).assert().success();
    let out = oughta(p)
        .args(["run", "meta", "--format", "json"])
        .env("OUGHTA_FOO", "bar")
        .output()
        .unwrap();
    let v: Value = serde_json::from_slice(&out.stdout).unwrap();
    // Its name, the target's store, writes discarded, nothing injected.
    assert_eq!(v["oughts"][0]["reason"], "x 5 5 False", "{v}");
    assert!(read(p, ".oughta/rigs/x/state/store.json").contains('5'));
    assert_eq!(
        read(p, ".oughta/rigs/x/state/history.jsonl")
            .lines()
            .count(),
        1
    );
}
