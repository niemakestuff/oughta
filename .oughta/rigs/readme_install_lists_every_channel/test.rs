use crate::common;
use common::{assert_has, file};

#[test]
fn readme_install_lists_every_channel() {
    let readme = file("README.md");
    assert_has(
        "README.md",
        &readme,
        &[
            "## Install\n\nThe same program, whichever way you install it:\n",
            "| **Rust** | `cargo install oughta` · `cargo binstall oughta` |\n",
            "| **Node** | `npm install -g oughta` · `npx oughta` |\n",
            "| **Python** | `pip install oughta` · `uv tool install oughta` · `uvx oughta` |\n",
            "| **Anything else** | Installers and archives for Linux, macOS and Windows on [GitHub Releases](https://github.com/niemakestuff/oughta/releases) |\n",
        ],
    );
}
