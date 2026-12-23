use crate::helpers::agents::*;

#[test]
fn help_agents_teaches_dated_pauses() {
    let text = help("agents");
    assert_in_order(
        "agents",
        &text,
        &[
            "| \"Use it, but less strictly\"",
            "A pause with an end date is one too, whose intent states the date",
            "its rig reads `ctx.current_time`, so the check comes back by itself.",
        ],
    );
}
