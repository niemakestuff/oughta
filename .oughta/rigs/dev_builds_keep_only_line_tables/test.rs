use crate::common;
use common::{assert_has, file};

#[test]
fn dev_builds_keep_only_line_tables() {
    let manifest = file("Cargo.toml");
    assert_has(
        "Cargo.toml",
        &manifest,
        &[
            "
[profile.dev]
debug = \"line-tables-only\"
",
            "
[profile.dev.package.\"*\"]
debug = false
",
        ],
    );
}
