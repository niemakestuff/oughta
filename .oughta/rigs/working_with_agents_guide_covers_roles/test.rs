use crate::helpers::docs_behaviors::*;

#[test]
fn working_with_agents_guide_covers_roles() {
    let text = help("guide/working-with-agents");
    assert_in_order(
        "oughta help guide/working-with-agents",
        &text,
        &[
            "## How agents find it",
            "`oughta init` adds a short section to `AGENTS.md`",
            "built into the binary, so it always matches the installed version",
            "ships no agent skills or other agent-specific files",
            "## What the agent does",
            "Records the request as oughts in `oughts/`",
            "Builds each ought's rig, shows it can fail, and locks it.",
            "Changes the subject until the oughts pass.",
            "which the agent relays",
            "## What the tool enforces",
            "can't be locked",
            "drift fails every run",
            "No flag relaxes this.",
            "is checked by audits, run by an agent that didn't build the rigs",
            "and by meta-oughts",
            "## What the human does",
            "Run `oughta init` once.",
            "Edit `oughts/` if a requirement is wrong",
            "Review the requirements, and the subject if you like, rather than the rigs",
            "ask an agent for an audit at any time",
            "Don't edit `.oughta/`",
            "ask the human before sending it (`oughta help feedback`)",
        ],
    );
}
