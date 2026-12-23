use crate::common;
use crate::helpers::docs_behaviors::*;
use common::file;

#[test]
fn readme_features_list() {
    let readme = file("README.md");
    let start = readme.find("## Features\n").expect("a Features section");
    let section = &readme[start..start + readme[start..].find("\n## ").unwrap()];
    assert_in_order(
        "the README's Features",
        section,
        &[
            "- **Not just code.**",
            "anything a program can read.",
            "- **Any coding agent** that can run commands. `oughta init` points it to oughta in `AGENTS.md`.",
            "- **One binary.** Linux, macOS and Windows.",
            "No account, no config file, and no AI or network calls of its own.",
        ],
    );
}
