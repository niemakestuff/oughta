use crate::common;
use crate::helpers::state::*;
use common::{json, lock, write};
use std::time::Instant;

#[test]
fn oughts_run_in_parallel() {
    // One ought of 4 seconds per core: all in one round only if every core reads one. With a
    // worker fewer than the cores, one would wait for another, and the run takes 8 seconds.
    let cores = std::thread::available_parallelism().map_or(1, |n| n.get());
    assert!(cores >= 2, "one core can't show oughts read in parallel");
    let dir = common::project();
    let p = dir.path();
    let mut spec = String::from("intent: t\n");
    for n in 0..cores {
        spec.push_str(&format!("o{n}:\n  intent: O{n}.\n  when: always\n"));
        write(
            p,
            &format!(".oughta/rigs/o{n}/rig.star"),
            &format!(
                "def probe(ctx: ProbeContext) -> Verdict:\n    ctx.run_command({})\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().set_probe(probe, timeout_in_ms = 60000)\n",
                sleep_cmd("\"4\"")
            ),
        );
    }
    write(p, "oughts/t.yaml", &spec);
    assert_eq!(lock(p, &[]).0, 0);
    let started = Instant::now();
    let (code, v) = json(p, &["run"]);
    let took = started.elapsed().as_secs_f64();
    assert_eq!(code, 0, "{v}");
    assert!(took < 8.0, "took {took}s with {cores} cores");
    let rows = v["oughts"].as_array().unwrap();
    assert_eq!(rows.len(), cores, "{v}");
    for row in rows {
        assert!(row["probe_ms"].as_u64().unwrap() >= 4000, "{row}");
    }
}
