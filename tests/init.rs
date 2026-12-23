#[path = "../.oughta/shared/rust/common.rs"]
mod common;
#[path = "../.oughta/shared/rust/helpers/init.rs"]
mod helpers;

use helpers::*;

use common::{oughta, read, write};
use predicates::prelude::*;
use predicates::str::contains;

#[test]
fn init_markers_only_on_their_own_lines() {
    let prose =
        "# Mine\n\nSections sit between `<!-- oughta:start -->` and `<!-- oughta:end -->`.\n";
    // No section yet: the prose is kept and the section appended.
    let dir = common::project();
    let p = dir.path();
    write(p, "AGENTS.md", prose);
    oughta(p)
        .args(["init", "--agents-md", "yes"])
        .assert()
        .success();
    assert_eq!(read(p, "AGENTS.md"), format!("{prose}\n{SECTION}\n"));
    // A re-run finds the section current.
    oughta(p)
        .arg("init")
        .assert()
        .success()
        .stdout(contains("AGENTS.md").not());
    // An old section, its markers indented: updated, the prose kept.
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "AGENTS.md",
        &format!("{prose}\n  <!-- oughta:start -->\nold\n<!-- oughta:end -->  \nafter\n"),
    );
    oughta(p)
        .args(["init", "--agents-md", "yes"])
        .assert()
        .success();
    assert_eq!(
        read(p, "AGENTS.md"),
        format!("{prose}\n  {SECTION}  \nafter\n")
    );
    // Only mentioned, the end marker isn't an unmatched one.
    let dir = common::project();
    let p = dir.path();
    let text = "Ends at `<!-- oughta:end -->`.\n";
    write(p, "AGENTS.md", text);
    oughta(p)
        .args(["init", "--agents-md", "yes"])
        .assert()
        .success();
    assert_eq!(read(p, "AGENTS.md"), format!("{text}\n{SECTION}\n"));
}
