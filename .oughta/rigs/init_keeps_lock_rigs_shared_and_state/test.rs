use crate::common;
use common::{oughta, read, write};

#[test]
fn init_rerun_keeps_everything() {
    let dir = common::project();
    let p = dir.path();
    let kept = [
        ("oughts/a.yaml", "a:\n  intent: mine\n  checked: always\n"),
        (".oughta/oughta.lock", "format_version: 2\noughts: {}\n"),
        (".oughta/rigs/a/rig.star", "x"),
        (".oughta/shared/h.star", "y"),
        (".oughta/rigs/a/state/last.json", "z"),
        (".oughta/audits/20261222T230415Z-a1b2.yaml", "w"),
    ];
    for (path, text) in kept {
        write(p, path, text);
    }
    write(p, ".oughta/.gitignore", "custom\n");
    oughta(p).arg("init").assert().success();
    assert_eq!(
        read(p, ".oughta/.gitignore"),
        "custom\nrigs/*/state/\nrun.guard\n"
    );
    // Writing the AGENTS.md section and the workflows too.
    oughta(p)
        .args(["init", "--agents-md", "yes", "--ci-setup", "github"])
        .assert()
        .success();
    for (path, text) in kept {
        assert_eq!(read(p, path), text, "{path}");
    }
}
