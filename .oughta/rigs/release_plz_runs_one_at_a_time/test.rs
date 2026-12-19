use crate::common;
use common::{assert_has, file};

#[test]
fn release_plz_runs_one_at_a_time() {
    let workflow = file(".github/workflows/release-plz.yml");
    assert_has(
        "release-plz.yml",
        &workflow,
        &["    concurrency:\n      group: release-plz\n      cancel-in-progress: false\n"],
    );
    let tag = workflow
        .find("command: release\n")
        .expect("release-plz.yml tags");
    let pr = workflow
        .find("command: release-pr\n")
        .expect("release-plz.yml opens the release PR");
    assert!(tag < pr, "tags before opening the release PR");
}
