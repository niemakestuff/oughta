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
            "Your review is best spent on the oughts in `oughts/`",
            "and on the code if you like",
            "Leave the checks to your agents",
            "a check is often longer than the code it checks",
            "the test cases, locking and audits above already cover it",
            "Ask your agent for an audit at any time, for example before a release.",
        ],
    );
}
