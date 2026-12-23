use crate::common;
use common::{assert_has, file};

#[test]
fn agents_read_oughts_with_the_build_under_test() {
    let agents = file("AGENTS.md");
    assert_has(
        "AGENTS.md",
        &agents,
        &[
            "Read this repository's oughts with the build under test, never an installed `oughta`",
            "copy `target/debug/oughta` (`oughta.exe` on Windows) to the temp directory, and run that copy",
            "The rigs rebuild `target/debug/oughta` while they run",
        ],
    );
}
