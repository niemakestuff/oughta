use crate::common;
use common::{assert_has, file};

#[test]
fn dist_installs_into_cargo_home() {
    let dist = file("dist-workspace.toml");
    assert_has(
        "dist-workspace.toml",
        &dist,
        &[
            "\nci = \"github\"\n",
            "\nallow-dirty = [\"ci\"]\n",
            "\ninstall-path = \"CARGO_HOME\"\n",
            "\ninstall-updater = false\n",
        ],
    );
}
