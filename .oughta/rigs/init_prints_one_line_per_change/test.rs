use crate::common;
use common::output;

#[test]
fn init_prints_one_line_per_change() {
    let dir = tempfile::tempdir().unwrap();
    let (code, out, err) = output(
        dir.path(),
        &["init", "--agents-md", "yes", "--ci-setup", "github"],
    );
    assert_eq!(code, 0, "{err}");
    assert_eq!(
        out.lines().collect::<Vec<_>>(),
        [
            "Created oughts/",
            "Created .oughta/",
            "Created .oughta/rigs/",
            "Created .oughta/shared/",
            "Created .oughta/audits/",
            "Created .oughta/.gitignore",
            "Created AGENTS.md",
            "Agents that read a different file won't see it: point that file at AGENTS.md (CLAUDE.md can import it with the line @AGENTS.md).",
            "Created .github/workflows/oughta.yml",
            "Created .github/workflows/oughta-rerun.yml",
            "",
            "Existing tests or docs? Ask your agent to move them into oughta.",
        ]
    );
    // Nothing left to do: only the blank line and the migration line.
    let (_, again, _) = output(
        dir.path(),
        &["init", "--agents-md", "yes", "--ci-setup", "github"],
    );
    assert_eq!(
        again,
        "\nExisting tests or docs? Ask your agent to move them into oughta.\n"
    );
}
