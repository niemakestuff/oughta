use crate::common;
use common::{assert_has, file};

#[test]
fn github_release_uploads_only_files() {
    // dist leaves each archive's staging directory in target/distrib, and gh release upload
    // fails on a directory.
    let release = file(".github/workflows/release.yml");
    assert_has(
        "release.yml",
        &release,
        &[
            "find artifacts/target/distrib -maxdepth 1 -type f -exec gh release upload \"$GITHUB_REF_NAME\" --clobber {} +",
        ],
    );
    assert!(
        !release.contains("artifacts/target/distrib/*"),
        "release.yml uploads target/distrib's directories"
    );
}
