use crate::common;
use crate::helpers::run_behaviors::*;
use common::{PASSING_RIG, write};
use serde_json::Value;
use std::time::Duration;

#[test]
fn boundary_hashed_before_drift() {
    // `slow` takes its whole 5 seconds to load, so working out drift takes that long; `x` is
    // assessed before it, then its rig is edited while `slow` loads.
    let dir = project(
        &spec(&[("x", "always"), ("slow", "always")], ""),
        &[("x", &fail_rig("locked rig"))],
    );
    let p = dir.path();
    locked(p, &["x"]);
    write(
        p,
        ".oughta/rigs/slow/rig.star",
        "def spin() -> int:\n    n = 0\n    for i in range(1000000000):\n        n += i\n    return n\n\nN = spin()\n\ndef probe(ctx: ProbeContext) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n",
    );
    let child = std::process::Command::new(common::bin())
        .current_dir(p)
        .env_remove("OUGHTA_IS_RUNNING")
        .args(["run", "--format", "json"])
        .stdout(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    std::thread::sleep(Duration::from_millis(1500));
    write(p, ".oughta/rigs/x/rig.star", PASSING_RIG);
    let out = child.wait_with_output().unwrap();
    let v: Value = serde_json::from_slice(&out.stdout).unwrap();
    // Either x was assessed after the edit (MODIFIED, not read) or the run saw the edit (ERROR):
    // never a reading of the new rig, nor of the locked rig read from its old source.
    let x = row(&v, "x");
    assert!(
        (x["result"] == "read"
            && x["verdict"] == "ERROR"
            && x["reason"] == "boundary modified during the run")
            || (x["result"] == "not_run" && x["drift"] == "MODIFIED"),
        "{x}"
    );
    assert!(
        !p.join(".oughta/rigs/x/state/last.json").exists(),
        "nothing recorded"
    );
}
