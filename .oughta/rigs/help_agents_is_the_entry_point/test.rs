use crate::helpers::agents::*;

#[test]
fn help_agents_is_the_entry_point() {
    let text = help("agents");
    assert_teaches(
        "agents",
        &text,
        &[
            // What oughta is, and that it never calls the agent.
            "`oughts/`",
            "`.oughta/`",
            "never calls you",
            // Every request goes through the spec first.
            "Every request goes through the spec first",
            "**Spec.**",
            "**Red.**",
            "**Green.**",
            "**Refactor.**",
            // Requests that don't fit the cycle.
            "Requests that don't fit the cycle",
            "Just a question",
            "\"Edit this directly\"",
            "\"Don't use oughta\"",
            "\"Use it, but less strictly\"",
            "no override flags",
            // Offering migration.
            "Offer migration",
            "Offer once per source",
            // Relaying requirement changes in plain words.
            "Relay requirement changes",
            "in plain words",
            // The two directories.
            "The two directories",
            // Reading the spec before the code.
            "Read the spec before the code",
            "oughta status -v --depth 1",
            "read their rigs",
            // The index of the other topics.
            "oughta help rig",
            "oughta help spec",
            "oughta help triage",
            "oughta help audit",
            "oughta help migrate",
            "oughta help feedback",
            "oughta help contract",
        ],
    );
}
