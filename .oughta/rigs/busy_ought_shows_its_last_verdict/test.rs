use crate::common;
use crate::helpers::state::*;
use common::{PASSING_RIG, human, json, read};
use std::time::{Duration, Instant};

#[test]
fn busy_ought_shows_its_last_verdict() {
    let dir = one("always", PASSING_RIG);
    let p = dir.path();
    assert_eq!(human(p, &["run"]).0, 0);
    let path = p.join(".oughta/rigs/x/state/.guard");
    let mut held = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(&path)
        .unwrap();
    held.lock().unwrap();
    use std::io::Write;
    held.set_len(0).unwrap();
    held.write_all(b"holder\n").unwrap();
    let readings = history(p).len();
    for command in ["run", "drill"] {
        let started = Instant::now();
        let (code, out) = human(p, &[command]);
        assert!(
            started.elapsed() < Duration::from_secs(20),
            "it doesn't wait"
        );
        assert_eq!(code, 0, "{command}: {out}");
        assert!(
            out.contains("✓ PASS") && out.contains("being read by another run (started "),
            "{command}: {out}"
        );
        // The age since the other run started follows, such as "3s ago".
        let age = out
            .split("being read by another run (started ")
            .nth(1)
            .and_then(|rest| rest.split(')').next())
            .unwrap_or("");
        let number = age
            .strip_suffix(" ago")
            .map(|n| n.trim_end_matches(['s', 'm', 'h', 'd']));
        assert!(
            number.is_some_and(|n| !n.is_empty() && n.parse::<u64>().is_ok()),
            "{command}: {out}"
        );
        let (_, v) = json(p, &[command]);
        assert_eq!(v["oughts"][0]["result"], "busy", "{v}");
    }
    assert_eq!(history(p).len(), readings, "nothing recorded");
    // Without a verdict that counts, it's not passing.
    std::fs::remove_file(p.join(".oughta/rigs/x/state/last.json")).unwrap();
    let (code, out) = human(p, &["run"]);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("being read by another run"), "{out}");
    held.unlock().unwrap();
    drop(held);
    assert_eq!(
        read(p, ".oughta/rigs/x/state/.guard"),
        "holder\n",
        "never truncated by a busy run"
    );
    assert_eq!(human(p, &["run"]).0, 0);
}
