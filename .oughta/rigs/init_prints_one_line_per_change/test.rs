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
            "Created .oughta/.gitignore (keeps rig state and run.lock out of git)",
            "Created AGENTS.md with the oughta section.",
            "Agents that read a different file (for example CLAUDE.md) won't see it: point that file at AGENTS.md, for example with a CLAUDE.md symlink.",
            "Created .github/workflows/oughta.yml: on every push and pull request it runs `oughta drill` on Linux, macOS and Windows.",
            "Existing tests or docs? Ask your agent to move them into oughta.",
        ]
    );
    // Nothing left to do: only the migration line.
    let (_, again, _) = output(
        dir.path(),
        &["init", "--agents-md", "yes", "--ci-setup", "github"],
    );
    assert_eq!(
        again,
        "Existing tests or docs? Ask your agent to move them into oughta.\n"
    );
}
