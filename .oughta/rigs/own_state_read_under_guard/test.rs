use crate::common;
use crate::helpers::run::*;
use common::{lock, oughta, write};
use std::time::{Duration, Instant};

/// A rig whose drift takes about 5 seconds to work out: loading it runs until the load limit.
const SLOW_TO_LOAD: &str = "def main() -> Rig:
    n = 0
    for _ in range(100000):
        for _ in range(100000):
            n += 1
    return Rig()
";

#[test]
fn own_state_read_under_guard() {
    // x reports the previous reading and store it saw. Run A reads x and waits for `go` while
    // holding x's guard. Run B starts meanwhile, but works out slow's drift for about 5 seconds
    // before reading x; `go` comes during that time, so A's reading is done by the time B
    // takes x's guard, and B must see it rather than the state x had when B started.
    let x = probe_rig(
        "[int], OUGHTA_ROLE: str = \"\"",
        &format!(
            "    p = ctx.previous_reading\n    seen = \"none\" if p == None else (\"fail\" if p.verdict_kind == Verdict.Fail else \"pass\")\n    stored = ctx.read_store()\n    if OUGHTA_ROLE == \"first\":\n        {}\n{}        ctx.write_store(2)\n        return Verdict.Pass\n    ctx.write_store(1)\n    return Verdict.Fail(\"%s %s\" % (seen, stored))",
            touch_marker(),
            wait_for("\"go\"", "        ")
        ),
        120000,
    );
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/t.yaml",
        "intent: t\nx:\n  intent: X.\n  checked: always\nslow:\n  intent: Slow.\n  checked: always\n",
    );
    write(p, ".oughta/rigs/x/rig.star", &x);
    write(p, ".oughta/rigs/slow/rig.star", common::PASSING_RIG);
    assert_eq!(lock(p, &[]).0, 0);
    write(p, ".oughta/rigs/slow/rig.star", SLOW_TO_LOAD);
    // B can only show the order when A finishes within B's 5 seconds: on a machine too busy for
    // that, B finds x busy, and the attempt is made again.
    for attempt in 1..=3 {
        for marker in ["go", "x.done"] {
            let _ = std::fs::remove_file(p.join(marker));
        }
        // x's last reading before A: FAIL, with 1 stored.
        let before = run(p, &["x"]).1;
        assert_eq!(before["x"]["verdict"], "FAIL", "{before:?}");
        let first = {
            let p = p.to_path_buf();
            std::thread::spawn(move || {
                oughta(&p)
                    .args(["run", "x"])
                    .env("OUGHTA_ROLE", "first")
                    .output()
                    .unwrap()
            })
        };
        let start = Instant::now();
        while !p.join("x.done").exists() {
            assert!(start.elapsed() < Duration::from_secs(60), "A never started");
            std::thread::sleep(Duration::from_millis(50));
        }
        let second = {
            let p = p.to_path_buf();
            std::thread::spawn(move || run(&p, &["x", "slow"]).1)
        };
        std::thread::sleep(Duration::from_millis(1500));
        write(p, "go", "");
        let first = first.join().unwrap();
        assert_eq!(first.status.code(), Some(0), "{first:?}");
        let rows = second.join().unwrap();
        let reason = rows["x"]["reason"].as_str().unwrap_or("");
        if rows["x"]["verdict"] != "FAIL" && attempt < 3 {
            continue;
        }
        assert_eq!(
            reason, "pass 2",
            "A's reading and store, not those of when B started: {rows:?}"
        );
        return;
    }
}
