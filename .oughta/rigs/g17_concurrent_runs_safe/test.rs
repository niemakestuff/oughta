use crate::common;
use crate::helpers::run::*;
use common::{lock, oughta, read, sleep_cmd, write};
use serde_json::Value;
use std::time::Duration;

#[test]
fn g17_concurrent_runs_safe() {
    let dir = common::project();
    let p = dir.path();
    let mut spec = String::from("intent: t\n");
    for n in 0..6 {
        spec.push_str(&format!("o{n}:\n  intent: O{n}.\n  checked: always\n"));
        write(
            p,
            &format!(".oughta/rigs/o{n}/rig.star"),
            &probe_rig(
                "",
                &format!(
                    "    ctx.write_store((ctx.read_store() or 0) + 1)\n    ctx.run_command({})\n    return Verdict.Pass",
                    sleep_cmd(1)
                ),
                30000,
            )
            .replace("ctx: ProbeContext", "ctx: ProbeContext[int]"),
        );
    }
    write(p, "oughts/t.yaml", &spec);
    assert_eq!(lock(p, &[]).0, 0);
    assert_eq!(run(p, &[]).0, 0);
    // A run that finds an ought busy shows its last verdict instead of waiting.
    let a = oughta(p).arg("run").spawn_handle();
    let b = oughta(p).args(["run", "o0", "o1", "o2"]).spawn_handle();
    let (a, b) = (a.join().unwrap(), b.join().unwrap());
    assert_eq!((a, b), (0, 0));
    // Every state file is whole.
    for n in 0..6 {
        for line in read(p, &format!(".oughta/rigs/o{n}/state/history.jsonl")).lines() {
            serde_json::from_str::<Value>(line).unwrap();
        }
        for file in ["last.json", "store.json"] {
            let text = read(p, &format!(".oughta/rigs/o{n}/state/{file}"));
            serde_json::from_str::<Value>(&text).unwrap_or_else(|e| panic!("o{n} {file}: {e}"));
        }
    }
}

#[test]
fn g17_busy_oughts_never_block() {
    // slow sleeps for OUGHTA_SECS seconds; quick passes at once.
    let sleep = if cfg!(windows) {
        "[\"ping\", \"-n\", str(int(OUGHTA_SECS) + 1), \"127.0.0.1\"]"
    } else {
        "[\"sleep\", OUGHTA_SECS]"
    };
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/t.yaml",
        "intent: t\nslow:\n  intent: S.\n  checked: always\nquick:\n  intent: Q.\n  checked: always\n",
    );
    write(
        p,
        ".oughta/rigs/slow/rig.star",
        &probe_rig(
            ", OUGHTA_SECS: str = \"0\"",
            &format!("    ctx.run_command({sleep})\n    return Verdict.Pass"),
            60000,
        ),
    );
    write(p, ".oughta/rigs/quick/rig.star", common::PASSING_RIG);
    assert_eq!(lock(p, &[]).0, 0);
    assert_eq!(run(p, &[]).0, 0);
    // a holds slow for 20 seconds; b, started once a is reading it, doesn't wait for it.
    let a = oughta(p)
        .args(["run", "slow"])
        .env("OUGHTA_SECS", "20")
        .spawn_handle();
    std::thread::sleep(Duration::from_millis(3000));
    let (code, rows) = run(p, &[]);
    // b returned while a still held slow: it didn't wait for it. (No time limit: a
    // loaded machine can make b itself slow.)
    assert!(!a.is_finished(), "b returned only after a ended");
    assert_eq!(code, 0);
    assert_eq!(
        (
            rows["slow"]["result"].as_str(),
            rows["slow"]["verdict"].as_str()
        ),
        (Some("busy"), Some("PASS"))
    );
    assert_eq!(rows["quick"]["result"], "read");
    assert_eq!(a.join().unwrap(), 0);
}
