use crate::common;
use common::file;

#[test]
fn dist_builds_with_the_release_profile() {
    // dist builds with `--profile dist`: without the profile, every release build fails.
    let manifest = file("Cargo.toml");
    assert!(
        manifest.contains("\n[profile.dist]\ninherits = \"release\"\n"),
        "Cargo.toml has no dist profile inheriting release"
    );
}
