use crate::common;
use crate::helpers::docs_behaviors::*;
use common::file;

#[test]
fn readme_trusting_the_checks_lists_safeguards() {
    let readme = file("README.md");
    let start = readme
        .find("## Trusting the checks\n")
        .expect("a Trusting the checks section");
    let section = &readme[start..start + readme[start..].find("\n## ").unwrap()];
    assert_in_order(
        "the README's Trusting the checks",
        section,
        &[
            "These help you trust the checks your agent writes:",
            "- **Test cases.** A check can include cases that should pass and cases that should fail.",
            "You can't lock it until every case gives the expected result.",
            "- **Edits are caught.** If a rule or its check changes, the rule fails until it's locked again.",
            "- **Audits.** When you ask, another agent reviews checks it didn't write",
            "records its findings in `.oughta/audits/`.",
        ],
    );
}
