use crate::common;
use crate::helpers::state::*;
use common::{human, json};

#[test]
fn drill_probes_ignore_busy_oughts() {
    let rig = "def judge(n: int) -> Verdict:\n    if n < 10:\n        return Verdict.Pass\n    return Verdict.Fail(\"%d is too big\" % n)\n\n\
def probe(ctx: ProbeContext) -> Verdict:\n    return judge(1)\n\n\
def case(ctx: ProbeContext, param: int) -> Verdict:\n    return judge(param)\n\n\
def main() -> Rig:\n    return Rig().set_probe(probe).set_drill_probe(case, cases = [(1, Verdict.Pass), (50, Verdict.Fail)])\n";
    let dir = one("always", rig);
    let p = dir.path();
    assert_eq!(human(p, &["run"]).0, 0);
    let mut held = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(p.join(".oughta/rigs/x/state/.lock"))
        .unwrap();
    held.lock().unwrap();
    use std::io::Write;
    held.set_len(0).unwrap();
    held.write_all(b"holder\n").unwrap();
    // The drill probe runs anyway; a reading doesn't.
    let (code, out) = human(p, &["drill"]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("✓ DRILL PASS"), "{out}");
    assert!(!out.contains("being read by another run"), "{out}");
    let (_, v) = json(p, &["drill"]);
    assert_eq!(v["oughts"][0]["result"], "drilled", "{v}");
    let (_, out) = human(p, &["run"]);
    assert!(out.contains("being read by another run"), "{out}");
    held.unlock().unwrap();
}
