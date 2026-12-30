use crate::common;
use crate::helpers::docs_behaviors::*;
use common::file;

#[test]
fn readme_says_who_reviews_what() {
    let readme = file("README.md");
    let start = readme
        .find("## Who reviews what\n")
        .expect("a Who reviews what section");
    let section = &readme[start..start + readme[start..].find("\n## ").unwrap()];
    assert_in_order(
        "the README's Who reviews what",
        section,
        &[
            "Review the oughts in `oughts/`",
            "and the code if you like",
            "Leave the checks to your agents",
            "test cases, locks and audits cover them",
            "Ask for an audit any time, such as before a release.",
        ],
    );
}
