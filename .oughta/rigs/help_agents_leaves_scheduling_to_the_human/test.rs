use crate::common;
use common::file;

fn one_line(path: &str) -> String {
    file(path).split_whitespace().collect::<Vec<_>>().join(" ")
}

#[test]
fn help_agents_leaves_scheduling_to_the_human() {
    let agents = one_line("docs/agents.md");
    for needed in [
        "**Change nothing outside the project unless the human asks.**",
        "doesn't ask you to schedule anything",
        "Don't register scheduled tasks, cron jobs or services, or install anything globally",
        "tell the human how they could start `oughta run` on a schedule",
    ] {
        assert!(agents.contains(needed), "help agents lacks {needed:?}");
    }
    let invoking = one_line("docs/cookbook/invoking.md");
    assert!(
        invoking.contains(
            "so it's the human's choice: an agent proposes one, and sets it up only when asked."
        ),
        "cookbook/invoking doesn't leave the trigger to the human"
    );
}
