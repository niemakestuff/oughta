use crate::common;
use common::{oughta, read, write};

#[test]
fn init_checks_the_lock_like_run() {
    for lock in [
        "<<<<<<< HEAD\nformat_version: 2\noughts: {}\n=======\n>>>>>>> other\n",
        "format_version: 2\noughts:\n  x:\n    intent_hash: nope\n",
        "format_version: 999\noughts: {}\n",
    ] {
        let dir = common::project();
        let p = dir.path();
        write(p, ".oughta/oughta.lock", lock);
        let init = oughta(p).arg("init").output().unwrap();
        let run = oughta(p).arg("run").output().unwrap();
        assert_eq!(init.status.code(), Some(2), "{lock}");
        assert_eq!(run.status.code(), Some(2), "{lock}");
        assert_eq!(
            String::from_utf8_lossy(&init.stderr),
            String::from_utf8_lossy(&run.stderr),
            "the same error as run"
        );
        assert_eq!(read(p, ".oughta/oughta.lock"), lock, "nothing repaired");
    }
}
