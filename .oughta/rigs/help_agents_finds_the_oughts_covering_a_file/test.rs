use crate::helpers::agents::*;

#[test]
fn help_agents_finds_the_oughts_covering_a_file() {
    let text = help("agents");
    assert_teaches(
        "agents",
        &text,
        &[
            "Before editing a file, grep `.oughta/rigs/` for its path to find the oughts that cover it.",
            "Grep for the module, package or binary name rigs reach it by, too.",
        ],
    );
}
