//! The run area: oughta's own errors, flags, the human and JSON output of `run`, `drill` and
//! `status`, commands and readings. Each test backs the ought of the same name.

#[path = "../.oughta/shared/rust/common.rs"]
mod common;
#[path = "../.oughta/shared/rust/helpers/run_behaviors.rs"]
mod helpers;

use helpers::*;

use std::time::Duration;

use common::{PASSING_RIG, lock, write};

// ---------------------------------------------------------------- errors

// ---------------------------------------------------------------- flags

// ---------------------------------------------------------------- human output

// ---------------------------------------------------------------- JSON output

// ---------------------------------------------------------------- commands and readings

// ---------------------------------------------------------------------------------------------
// Scaling

#[cfg(unix)]
#[test]
fn many_oughts_under_a_low_open_file_limit() {
    // A run keeps each ought it reads locked, an open file, until it writes the readings: started
    // with a soft limit of 64 open files, it still reads all 100.
    let dir = many_oughts(100);
    let p = dir.path();
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    let out = std::process::Command::new("sh")
        .args(["-c", "ulimit -S -n 64 && exec \"$0\" run --skip-cue"])
        .arg(common::bin())
        .current_dir(p)
        .env_remove("OUGHTA_IS_RUNNING")
        .env("NO_COLOR", "1")
        .output()
        .unwrap();
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(out.status.code(), Some(0), "{text}");
    assert!(text.contains("100 passed"), "{text}");
}

#[test]
fn run_and_lock_of_a_target_load_only_what_it_uses() {
    // quick's probe and drill probe use other by name alone, without loading its rig.
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/s.yaml",
        "intent: Three statements.\n\nquick:\n  intent: Quick holds.\n  checked: always\n\nother:\n  intent: Other holds.\n  checked: always\n\nslow:\n  intent: Slow holds.\n  checked: always\n",
    );
    write(
        p,
        ".oughta/rigs/quick/rig.star",
        "def probe(ctx: ProbeContext) -> Verdict:\n    ctx.create_context_for_rig(\"other\")\n    return Verdict.Pass\n\ndef drill(ctx: ProbeContext, param: int) -> Verdict:\n    ctx.create_context_for_rig(\"other\")\n    if param == 2:\n        return Verdict.Fail(\"two\")\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().probe(probe).drill_probe(drill, cases = [(1, Verdict.Pass), (2, Verdict.Fail)])\n",
    );
    write(p, ".oughta/rigs/other/rig.star", PASSING_RIG);
    let (code, text) = lock(p, &[]);
    assert_eq!(code, 1, "only quick and other are locked: {text}");
    // Loading this rig runs until the 5-second limit.
    write(
        p,
        ".oughta/rigs/slow/rig.star",
        "def main() -> Rig:\n    n = 0\n    for _ in range(100000):\n        for _ in range(100000):\n            n += 1\n    return Rig()\n",
    );
    for command in ["lock", "run"] {
        let all = timed(p, &[command], 1);
        assert!(
            all >= Duration::from_secs(4),
            "{command}: loading slow took only {all:?}"
        );
        let took = timed(p, &[command, "quick"], 0);
        assert!(
            took < Duration::from_secs(4),
            "{command} quick took {took:?}"
        );
    }
}
