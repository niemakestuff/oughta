use crate::helpers::agents::*;

#[test]
fn help_agents_makes_the_spec_the_source_of_truth() {
    let text = help("agents");
    assert_teaches(
        "agents",
        &text,
        &[
            "The spec is the source of truth",
            "every requirement, behavior and decision the system must keep is an ought",
            // Plans handed over as the work become oughts before any code.
            "Plans and design docs become oughts first",
            "`wip: true`",
            "before you write any code",
            "A goal you can't break down yet is a WIP ought with no `checked` and no children",
            // Native tests don't replace oughts.
            "Native tests don't replace oughts",
            "is a gap",
            "whose rig checks that behavior itself",
        ],
    );
}
