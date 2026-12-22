use crate::common;
use crate::helpers::init_cli_and_guides::*;
use common::assert_has;

#[test]
fn guide_rigs_and_shared_page() {
    let text = help("guide/rigs-and-shared");
    assert_has(
        "guide/rigs-and-shared",
        &text,
        &[
            "├── oughta.lock",
            "├── run.guard",
            "│       ├── rig.star",
            "│       └── state/",
            "├── audits/",
            "└── shared/",
            "`load()` paths start at the rig folder",
            "It's hashed into every rig",
            "load(\"rig:backups_fresh\", \"judge\")",
            "git-ignored, local to each machine, never hashed, and safe to delete",
            "Humans read them but don't edit them",
        ],
    );
}
