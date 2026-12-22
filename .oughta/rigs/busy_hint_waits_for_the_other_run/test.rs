use crate::common;
use crate::helpers::state::*;
use common::{PASSING_RIG, human};

#[test]
fn busy_hint_waits_for_the_other_run() {
    let dir = one("always", PASSING_RIG);
    let p = dir.path();
    let path = p.join(".oughta/rigs/x/state/.guard");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let held = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(&path)
        .unwrap();
    held.lock().unwrap();
    // --skip-cue would only find x busy again: the hint waits for the other run instead.
    let (code, out) = human(p, &["run"]);
    assert_eq!(code, 1, "{out}");
    assert!(
        out.contains(
            "no reading under the current rig yet: when the other run is done, run: oughta run x\n"
        ),
        "{out}"
    );
    assert!(!out.contains("--skip-cue"), "{out}");
    held.unlock().unwrap();
}
