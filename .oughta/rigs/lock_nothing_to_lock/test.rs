use crate::common;
use crate::helpers::drift_behaviors::*;
use common::{lock, read};
use std::time::Duration;

#[test]
fn lock_nothing_to_lock() {
    let dir = locked_project();
    let p = dir.path();
    let path = p.join(".oughta/oughta.lock");
    let before = std::fs::metadata(&path).unwrap().modified().unwrap();
    let text = read(p, ".oughta/oughta.lock");
    std::thread::sleep(Duration::from_millis(50));
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0);
    assert_eq!(
        out,
        "Nothing to lock: the lock already matches.\n\nNo requirement changes.\n"
    );
    assert_eq!(read(p, ".oughta/oughta.lock"), text);
    assert_eq!(
        std::fs::metadata(&path).unwrap().modified().unwrap(),
        before
    );
}
