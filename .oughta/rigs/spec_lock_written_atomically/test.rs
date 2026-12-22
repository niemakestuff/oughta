use crate::common;
use crate::helpers::spec_behaviors::*;
use common::{lock, read, write};

#[test]
fn spec_lock_written_atomically() {
    let dir = project_with(&["one"]);
    let p = dir.path();
    assert_eq!(lock(p, &[]).0, 0);
    assert!(
        !p.join(".oughta/oughta.lock.tmp").exists(),
        "no temporary file left"
    );
    let before = read(p, ".oughta/oughta.lock");
    // The temporary file can't be written: the lock stays as it was.
    write(
        p,
        "oughts/top.yaml",
        "intent: x\none:\n  intent: Changed.\n  checked: always\n",
    );
    std::fs::create_dir(p.join(".oughta/oughta.lock.tmp")).unwrap();
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 2, "{out}");
    assert!(
        out.contains("E0104: ") && out.contains("oughta.lock.tmp"),
        "{out}"
    );
    assert_eq!(read(p, ".oughta/oughta.lock"), before);
}
