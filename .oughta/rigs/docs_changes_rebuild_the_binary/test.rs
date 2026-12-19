use crate::common;
use common::file;

#[test]
fn docs_changes_rebuild_the_binary() {
    assert!(
        file("build.rs").contains("println!(\"cargo:rerun-if-changed=docs\");"),
        "build.rs doesn't rebuild on changes in docs/"
    );
    assert!(file("src/help.rs").contains("include_dir!(\"$CARGO_MANIFEST_DIR/docs\")"));
}
