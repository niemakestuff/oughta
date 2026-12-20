use crate::common;
use crate::helpers::agents::*;
use common::{oughta, read, write};

#[test]
fn agents_md_section_points_agents_at_oughta() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path();
    write(p, "AGENTS.md", "# Mine\n\nKeep this.\n");
    let out = oughta(p)
        .args(["init", "--agents-md", "yes", "--ci-setup", "none"])
        .output()
        .unwrap();
    assert!(out.status.success());
    // Agents that read another file are pointed at AGENTS.md through the human.
    let said = String::from_utf8_lossy(&out.stdout);
    assert!(
        said.contains(
            "point that file at AGENTS.md (CLAUDE.md can import it with the line @AGENTS.md)"
        ),
        "{said}"
    );
    let text = read(p, "AGENTS.md");
    assert!(text.starts_with("# Mine\n\nKeep this.\n"), "{text}");
    let section = agents_section(&text);
    for needed in [
        "## oughta",
        "This project uses oughta.",
        "The spec in `oughts/` is the source of truth: every requirement, behavior and decision is an ought there.",
        "Rigs and state are in `.oughta/`.",
        "Every request, plan or design doc becomes oughts first, test-first, before any code changes.",
        "Run `oughta help agents` before doing anything else.",
        "If oughta is a dev dependency, run it through the project: `npx oughta help agents`, `uv run oughta help agents`.",
    ] {
        assert!(
            section.contains(needed),
            "section lacks {needed}:\n{section}"
        );
    }
    // Re-running updates the section in place instead of adding a second one.
    let edited = text.replace("This project uses oughta.", "Old text.");
    write(p, "AGENTS.md", &format!("{edited}\nAfter.\n"));
    oughta(p)
        .args(["init", "--agents-md", "yes"])
        .assert()
        .success();
    let again = read(p, "AGENTS.md");
    assert_eq!(again.matches("<!-- oughta:start -->").count(), 1);
    assert_eq!(agents_section(&again), section);
    assert!(again.starts_with("# Mine\n\nKeep this.\n") && again.ends_with("\nAfter.\n"));
}
