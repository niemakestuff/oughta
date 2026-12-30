use crate::common;
use common::file;

#[test]
fn agents_md_compares_with_todays_use() {
    let agents = file("AGENTS.md")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let rule = agents
        .split("- When an experiment compares designs or versions of `oughta`")
        .nth(1)
        .expect("AGENTS.md has no rule on what experiments compare")
        .split(" - ")
        .next()
        .unwrap();
    assert!(
        rule.contains(
            "`oughta` as people use it today (the current docs, with an audit only now and then)"
        ),
        "the experiment rule doesn't name oughta as it's used today: {rule}"
    );
}
