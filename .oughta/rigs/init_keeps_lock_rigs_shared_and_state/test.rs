use crate::common;
use common::{oughta, read, write};

#[test]
fn init_rerun_keeps_everything() {
    let dir = common::project();
    let p = dir.path();
    write(p, ".oughta/oughta.lock", "format_version: 2\noughts: {}\n");
    write(p, ".oughta/rigs/a/rig.star", "x");
    write(p, ".oughta/shared/h.star", "y");
    write(p, ".oughta/rigs/a/state/last.json", "z");
    write(p, ".oughta/.gitignore", "custom\n");
    oughta(p).arg("init").assert().success();
    assert_eq!(read(p, ".oughta/rigs/a/state/last.json"), "z");
    assert_eq!(
        read(p, ".oughta/oughta.lock"),
        "format_version: 2\noughts: {}\n"
    );
    assert_eq!(read(p, ".oughta/rigs/a/rig.star"), "x");
    assert_eq!(read(p, ".oughta/shared/h.star"), "y");
    assert_eq!(
        read(p, ".oughta/.gitignore"),
        "custom\nrigs/*/state/\nrun.guard\n"
    );
}
