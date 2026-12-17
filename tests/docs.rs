//! Command examples in the docs run (section 13.4): `console` blocks in Markdown, and the cases
//! in tests/cmd/.
#[test]
fn docs_examples_run() {
    trycmd::TestCases::new()
        .case("tests/cmd/*.toml")
        .case("README.md")
        .case("docs/**/*.md");
}
