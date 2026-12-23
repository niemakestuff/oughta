use crate::helpers::docs_behaviors::*;

#[test]
fn help_agents_teaches_recording_decisions() {
    let text = help("agents");
    assert_in_order(
        "oughta help agents",
        &text,
        &[
            "## Record the decisions others must follow",
            "record it as an ought in the same change",
            "under an abstract ought such as `architecture`",
            "Their probes check the code's structure",
            "Before you build something, look for how it's already done.",
            "record the existing way as an ought before building on it",
            "Don't add a second way.",
            "Only the decision is an ought, not the reasoning.",
        ],
    );
    // What the agent decided itself waits for the human.
    crate::common::assert_has(
        "oughta help agents",
        &text,
        &[
            "Anything you decided yourself is a proposal: a stand-in's numbers, how you read an ambiguous request, behavior the code has now that looks like a bug, a request that contradicts an ought already in the spec.",
            "Ask the human before locking it, and keep it `wip` until then; never delete a recorded ought or its reason to make room.",
        ],
    );
}
