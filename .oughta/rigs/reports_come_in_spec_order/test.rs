use crate::common;
use crate::helpers::exit_and_output::*;
use common::{PASSING_RIG, human, json, lock, write};

#[test]
fn reports_come_in_spec_order() {
    let dir = common::project();
    let p = dir.path();
    let slow = |secs: &str| {
        format!(
            "def probe(ctx: ProbeContext) -> Verdict:\n    ctx.run_command({})\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().probe(probe, timeout_in_ms = 30000)\n",
            sleep_cmd(&format!("\"{secs}\""))
        )
    };
    write(
        p,
        "oughts/t.yaml",
        "intent: t\nz_slow:\n  intent: Z.\n  checked: always\na_fast:\n  intent: A.\n  checked: always\nm_mid:\n  intent: M.\n  checked: always\n",
    );
    write(p, ".oughta/rigs/z_slow/rig.star", &slow("2"));
    write(p, ".oughta/rigs/a_fast/rig.star", PASSING_RIG);
    write(p, ".oughta/rigs/m_mid/rig.star", &slow("1"));
    assert_eq!(lock(p, &[]).0, 0);
    // drill reads rigs without a drill probe too, so they finish in the same order as for run.
    for command in ["run", "drill"] {
        let (code, v) = json(p, &[command]);
        assert_eq!(code, 0, "{command}: {v}");
        let names: Vec<&str> = v["oughts"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| r["name"].as_str().unwrap())
            .collect();
        assert_eq!(names, ["z_slow", "a_fast", "m_mid"], "{command}");
        let (_, out) = human(p, &[command]);
        let z = out.find("z_slow").unwrap();
        let a = out.find("a_fast").unwrap();
        let m = out.find("m_mid").unwrap();
        assert!(z < a && a < m, "{command}: {out}");
    }
}
