use crate::common;
use crate::helpers::run_behaviors::*;
use common::write;
use std::time::Duration;

#[test]
fn run_waiting_for_lock_uses_the_new_lock() {
    // x's first drill case marks that `oughta lock` has started, then takes 2 seconds.
    let (mark, pause) = if cfg!(windows) {
        (
            "[\"cmd\", \"/c\", \"echo x> started.txt\"]",
            "[\"ping\", \"-n\", \"3\", \"127.0.0.1\"]",
        )
    } else {
        (
            "[\"sh\", \"-c\", \"echo x > started.txt\"]",
            "[\"sleep\", \"2\"]",
        )
    };
    let x = |reason: &str| {
        format!(
            "def probe(ctx: ProbeContext) -> Verdict:\n    return Verdict.Pass\n\ndef case(ctx: ProbeContext, param: int) -> Verdict:\n    if param == 1:\n        ctx.run_command({mark})\n        ctx.run_command({pause})\n        return Verdict.Pass\n    return Verdict.Fail(\"{reason}\")\n\ndef main() -> Rig:\n    return Rig().probe(probe, timeout_in_ms = 30000).drill_probe(case, cases = [(1, Verdict.Pass), (2, Verdict.Fail)])\n"
        )
    };
    let dir = project(&spec(&[("x", "always")], ""), &[("x", &x("old"))]);
    let p = dir.path();
    locked(p, &[]);
    for (command, reason) in [("run", "new"), ("drill", "newer")] {
        std::fs::remove_file(p.join("started.txt")).unwrap();
        // x's rig changes, so lock drills it again.
        write(p, ".oughta/rigs/x/rig.star", &x(reason));
        let locking = std::thread::spawn({
            let p = p.to_path_buf();
            move || go(&p, &["lock"])
        });
        let waited = std::time::Instant::now();
        while !p.join("started.txt").exists() {
            assert!(
                waited.elapsed() < Duration::from_secs(30),
                "lock never started"
            );
            std::thread::sleep(Duration::from_millis(20));
        }
        // This run or drill waits for the lock, then works out x's drift under the lock it wrote.
        let (code, v) = json(p, &[command]);
        let l = locking.join().unwrap();
        assert_eq!(l.code, 0, "{command}: {}{}", l.stdout, l.stderr);
        assert_eq!(
            (code, row(&v, "x")["drift"].as_str()),
            (0, Some("OK")),
            "{command}: {v}"
        );
    }
}
