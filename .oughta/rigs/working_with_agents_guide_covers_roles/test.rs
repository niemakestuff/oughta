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
            "## What the tool enforces",
            "can't be locked",
            "drift fails every run",
            "No flag relaxes this.",
            "is checked by audits, run by an agent that didn't build the rigs",
            "and by meta-oughts",
            "## What the human does",
            "Run `oughta init` once.",
            "Edit `oughts/` if a requirement is wrong",
            "Don't edit `.oughta/`",
            "ask the human before sending it (`oughta help feedback`)",
        ],
    );
}
