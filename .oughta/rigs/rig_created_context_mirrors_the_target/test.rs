use crate::common;
use crate::helpers::rig_behaviors::*;
use common::{lock, write};
use std::time::{Duration, Instant};

#[test]
fn rig_created_context_mirrors_the_target() {
    let x = "S = record(n = int)\n\ndef probe(ctx: ProbeContext[S]) -> Verdict:\n    ctx.write_store(S(n = 5))\n    return Verdict.Fail(\"x fails\")\n\ndef main() -> Rig:\n    return Rig().set_probe(probe)\n";
    let meta = "def probe(ctx: ProbeContext) -> Verdict:\n    c = ctx.create_context_for_rig(\"x\")\n    s = c.read_store()\n    return Verdict.Fail(\"%s %s %s %s\" % (c.previous_reading.verdict_kind == Verdict.Fail, type(s), s[\"n\"], c.current_time.unix_time_in_ms == ctx.current_time.unix_time_in_ms))\n\ndef main() -> Rig:\n    return Rig().set_probe(probe)\n";
    let dir = pair(x, meta);
    let p = dir.path();
    assert_eq!(lock(p, &[]).0, 0);
    run_row(p, "x", &["x"], &[]);
    let (_, row) = run_row(p, "meta", &["meta"], &[]);
    assert_eq!(row["reason"], "True dict 5 True", "{row}");
    // It runs within the caller's time limit.
    write(
        p,
        ".oughta/rigs/meta/rig.star",
        &format!(
            "def probe(ctx: ProbeContext) -> Verdict:\n    ctx.create_context_for_rig(\"x\").run_command({})\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().set_probe(probe, timeout_in_ms = 1000)\n",
            sleep_30()
        ),
    );
    assert_eq!(lock(p, &["meta"]).0, 0);
    let start = Instant::now();
    let (_, row) = run_row(p, "meta", &["meta"], &[]);
    assert_eq!(
        (&row["verdict"], &row["reason"]),
        (&"ERROR".into(), &"timeout".into()),
        "{row}"
    );
    assert!(start.elapsed() < Duration::from_secs(20));
    // With NAME's rig loaded, the store reads and writes as NAME's own type, so NAME's functions
    // work on it: a record stays a record, and writing one (discarded) is no error.
    let x = "S = record(n = int)\n\ndef probe(ctx: ProbeContext[S]) -> Verdict:\n    s = ctx.read_store()\n    ctx.write_store(S(n = 5))\n    if s != None:\n        return Verdict.Fail(\"stored %s\" % s)\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().set_probe(probe)\n";
    let meta = "load(\"rig:x\", other = \"probe\")\n\ndef probe(ctx: ProbeContext) -> Verdict:\n    return other(ctx.create_context_for_rig(\"x\"))\n\ndef main() -> Rig:\n    return Rig().set_probe(probe)\n";
    let dir = pair(x, meta);
    let p = dir.path();
    assert_eq!(lock(p, &[]).0, 0);
    let (_, row) = run_row(p, "meta", &["meta"], &[]);
    assert_eq!(row["verdict"], "PASS", "{row}");
    run_row(p, "x", &["x"], &[]);
    let (_, row) = run_row(p, "meta", &["meta"], &[]);
    assert_eq!(
        (&row["verdict"], &row["reason"]),
        (&"FAIL".into(), &"stored record[S](n=5)".into()),
        "{row}"
    );
}
