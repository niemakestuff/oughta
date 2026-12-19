use crate::common;
use crate::helpers::init_cli_and_guides::*;
use common::assert_has;

#[test]
fn guide_hashing_boundary_page() {
    let text = help("guide/hashing-boundary");
    let paragraph = text
        .lines()
        .find(|l| l.starts_with("> "))
        .expect("the boundary paragraph");
    assert!(
        text.lines().nth(2) == Some(paragraph),
        "the paragraph isn't first"
    );
    assert!(
        help("contract").lines().any(|l| l == paragraph),
        "oughta help contract has another paragraph"
    );
    assert_has(
        "guide/hashing-boundary",
        &text,
        &[
            "## Inside the boundary",
            "## Outside the boundary",
            "| Libraries | ",
            "| Language versions | ",
            "| System tools, OS | ",
        ],
    );
}
