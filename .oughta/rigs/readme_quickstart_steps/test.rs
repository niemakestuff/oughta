use crate::common;
use crate::helpers::docs_behaviors::*;
use common::file;

#[test]
fn readme_quickstart_steps() {
    let readme = file("README.md");
    let start = readme.find("## Quickstart\n").unwrap();
    let section = &readme[start..start + readme[start..].find("\n## ").unwrap()];
    assert_in_order(
        "the README's Quickstart",
        section,
        &[
            "1. Add oughta as a dev dependency (or ask your agent to): `npm install --save-dev oughta` or `uv add --dev oughta`",
            "2. In your project, run `oughta init`.",
            "3. Ask your agent for something that should stay true",
            "4. Run `oughta run`",
            "It exits non-zero when a rule fails.",
        ],
    );
    assert!(!section.contains("\n5. "));
    let start = readme.find("## Install\n").unwrap();
    let install = &readme[start..start + readme[start..].find("\n## ").unwrap()];
    assert!(
        install.trim_end().ends_with(
            "Everything else is in `oughta help`, offline. [Issues and feedback](https://github.com/niemakestuff/oughta/issues)."
        ),
        "the README's Install section doesn't end by pointing at oughta help and the issues page"
    );
}
