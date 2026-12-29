use crate::helpers::agents::*;

#[test]
fn help_agents_checks_decisions_before_handing_over() {
    let text = help("agents");
    let line = text
        .lines()
        .find(|l| l.contains("Before handing the work back"))
        .expect("a line for before handing the work back");
    assert_teaches(
        "agents",
        line,
        &[
            "go through the code you wrote or touched",
            "the number type for money and other amounts",
            "where a newly added dependency may be used",
            "must a later change keep doing it this way?",
            "it's an ought whose probe checks the code's structure",
            "choices made in earlier sessions that this change builds on",
        ],
    );
}
