use super::*;
use crate::command::ProcessTracker;
use crate::rig::context::TimeData;

/// A reading loads the rig itself, under its own 5 seconds: a rig that loads slowly gives the
/// probe a timeout, whatever the drift check found before.
#[test]
fn reading_load_has_five_seconds() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let write = |rel: &str, text: &str| {
        let path = root.join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    };
    write(
        "oughts/t.yaml",
        "intent: t\ntop:\n  intent: T.\n  checked: always\nmain:\n  intent: M.\n  checked: always\n",
    );
    let slow = "def spin() -> int:\n    n = 0\n    for i in range(1000000000):\n        n += i\n    return n\n\n";
    let probe = "def probe(ctx: ProbeContext) -> Verdict:\n    return Verdict.Pass\n\n";
    write(
        ".oughta/rigs/top/rig.star",
        &format!("{slow}N = spin()\n\n{probe}def main() -> Rig:\n    return Rig().probe(probe)\n"),
    );
    write(
        ".oughta/rigs/main/rig.star",
        &format!("{slow}{probe}def main() -> Rig:\n    spin()\n    return Rig().probe(probe)\n"),
    );
    let ws = Workspace::load(crate::project::Project {
        root: root.to_path_buf(),
    })
    .unwrap();
    let env = Arc::new(ReadingEnv {
        project_root: root.to_path_buf(),
        now: TimeData::local(jiff::Timestamp::now()),
        tracker: Arc::new(ProcessTracker::default()),
        minimal_env: Vec::new(),
        other_rigs: None,
        in_drill: false,
        fixtures: None,
        outside_tests: Mutex::default(),
    });
    for name in ["top", "main"] {
        let i = ws.spec.oughts.iter().position(|o| o.name == name).unwrap();
        let inv = Invocation {
            ws: &ws,
            i,
            env: env.clone(),
            previous: None,
            store: Arc::new(Mutex::new(StoreSlot::default())),
        };
        let start = Instant::now();
        let read = inv.read(true, None);
        let took = start.elapsed();
        let probe = read.probe.expect("a probe result");
        assert!(matches!(probe.result, Err(Failure::Timeout)), "{name}");
        assert!(
            took >= Duration::from_millis(4900) && took < Duration::from_secs(8),
            "{name}: {took:?}"
        );
    }
}
