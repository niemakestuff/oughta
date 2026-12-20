use crate::common;
use common::{assert_has, file};

#[test]
fn readme_install_lists_every_channel() {
    let readme = file("README.md");
    let start = readme.find("## Install\n").unwrap();
    let section = &readme[start..start + readme[start..].find("\n## ").unwrap()];
    // A dev dependency first, so the project pins the version; a global install after, as an option.
    assert_has(
        "the README's Install section",
        section,
        &[
            "## Install\n\nAdd oughta to your project as a dev dependency, so everyone working on it uses the same version:\n",
            "| **Node** | `npm install --save-dev oughta` | `npx oughta` |\n",
            "| **Python** | `uv add --dev oughta` | `uv run oughta` |\n",
            "| **Rust** | Cargo has no dev dependencies for tools: `cargo install oughta --version X.Y.Z --locked` | `oughta` |\n",
            "Or install it globally: `cargo install oughta` · `cargo binstall oughta` · `npm install -g oughta` · `pip install oughta` · `uv tool install oughta`, or an installer or archive for Linux, macOS and Windows from [GitHub Releases](https://github.com/niemakestuff/oughta/releases). It's the same program, whichever way you install it.\n",
        ],
    );
    let dev = section.find("--save-dev").unwrap();
    let global = section.find("install it globally").unwrap();
    assert!(dev < global, "the dev dependency comes first");
}
