use crate::common;
use common::file;

#[test]
fn principles_fast_without_rushing() {
    let note = file("docs/design/principles.md");
    let principle = note
        .lines()
        .find(|line| line.starts_with("9. **Fast, without rushing.**"))
        .expect("principle 9 isn't Fast, without rushing");
    for needed in [
        "takes as little time as it can without lowering quality or skipping steps",
        "has to raise what gets checked",
        "such as an audit, are for now and then",
    ] {
        assert!(principle.contains(needed), "principle 9 lacks {needed:?}");
    }
}
