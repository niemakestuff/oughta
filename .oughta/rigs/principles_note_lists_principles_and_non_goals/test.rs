use crate::helpers::docs_behaviors::*;

#[test]
fn principles_note_lists_principles_and_non_goals() {
    let text = help("design/principles");
    assert_in_order(
        "oughta help design/principles",
        &text,
        &[
            "**What `oughta` is for.**",
            "**Who uses it.** Agents, not people.",
            "## Principles",
            "0. **Keep it simple. This outranks every other principle.**",
            "1. **Rigs are small Starlark programs, run by `oughta` itself.**",
            "2. **The spec is prose only.**",
            "3. **The tool doesn't schedule**",
            "4. **The tool doesn't call agents.**",
            "5. **Never silently trust a stale rig.**",
            "6. **Enforce, don't rely on discipline.**",
            "7. **Strict, with no escape hatches.**",
            "8. **A low-level tool.**",
            "9. **Fast, without rushing.**",
            "## Simplicity",
            "**No configuration file.**",
            "## One behavior everywhere",
            "## Non-goals",
            "**No daemon, scheduler, watcher or built-in LLM integration.**",
            "**No guidance.**",
            "**No asynchronous or background probes**",
            "**No built-in performance thresholds.**",
            "**No running remotely or across machines.**",
            "**No persistence across machines.**",
        ],
    );
}
