use crate::common;
use crate::helpers::cli_and_workflows::*;
use common::{output, write};
use std::path::Path;

#[test]
fn init_agent_files_hint_wording() {
    let fresh = tempfile::tempdir().unwrap();
    let defaulted = tempfile::tempdir().unwrap();
    let mine = tempfile::tempdir().unwrap();
    write(mine.path(), "AGENTS.md", "# Mine\n");
    let outdated = tempfile::tempdir().unwrap();
    write(
        outdated.path(),
        "AGENTS.md",
        "<!-- oughta:start -->\nold\n<!-- oughta:end -->\n",
    );
    let yes: &[&str] = &["init", "--agents-md", "yes"];
    let cases: [(&Path, &[&str], &str); 4] = [
        (
            fresh.path(),
            yes,
            "Created AGENTS.md with the oughta section.",
        ),
        (
            defaulted.path(),
            &["init"],
            "Created AGENTS.md with the oughta section (the default; `oughta init --agents-md no` skips it).",
        ),
        (mine.path(), yes, "Added the oughta section in AGENTS.md."),
        (
            outdated.path(),
            yes,
            "Updated the oughta section in AGENTS.md.",
        ),
    ];
    for (dir, args, done) in cases {
        let (code, out, err) = output(dir, args);
        assert_eq!(code, 0, "{err}");
        let lines: Vec<&str> = out.lines().collect();
        let at = lines
            .iter()
            .position(|l| *l == done)
            .unwrap_or_else(|| panic!("no {done:?}: {out}"));
        assert_eq!(lines.get(at + 1), Some(&HINT), "{out}");
        assert_eq!(out.matches(HINT).count(), 1, "{out}");
        // Now current: left alone, with any answer.
        for args in [yes, &["init", "--agents-md", "no"], &["init"]] {
            let (code, out, err) = output(dir, args);
            assert_eq!(code, 0, "{err}");
            assert!(!out.contains("CLAUDE.md"), "{args:?}: {out}");
        }
    }
    // Skipped, then left as it is.
    let skipped = tempfile::tempdir().unwrap();
    for args in [&["init", "--agents-md", "no"][..], &["init"]] {
        let (code, out, err) = output(skipped.path(), args);
        assert_eq!(code, 0, "{err}");
        assert!(!out.contains("CLAUDE.md"), "{args:?}: {out}");
    }
}
