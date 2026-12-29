use crate::common;
use crate::helpers::docs_behaviors::*;
use common::file;

#[test]
fn readme_benchmarks_compare_with_and_without() {
    let readme = file("README.md");
    let compares = readme
        .find("## How it compares\n")
        .expect("a How it compares section");
    let start = readme
        .find("## Benchmarks\n")
        .expect("a Benchmarks section");
    let between = &readme[compares + 1..start];
    assert!(
        !between.contains("\n## "),
        "the Benchmarks section comes right after How it compares"
    );
    let section = &readme[start..start + readme[start..].find("\n## ").unwrap()];
    assert_in_order(
        "the README's Benchmarks",
        section,
        &[
            "the same requests on 8 small projects, with oughta and without it",
            "3 new projects, and 5 existing ones",
            "Each request started a new session.",
            "Hidden tests the agent never saw checked the requirements",
            "bugs planted in the code afterwards",
            "| | With oughta | Without |",
            "| Requirements kept (hidden tests passed) |",
            "| Planted bugs the project's own checks caught |",
            "| Cost per project |",
            "| Time per project |",
            "Measured in December 2026 with the version on `main`.",
        ],
    );
}
