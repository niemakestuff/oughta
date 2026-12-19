use crate::common;
use common::{output, read, write};

#[test]
fn init_unmatched_markers_refused_only_when_writing() {
    for (text, state) in [
        ("x\n<!-- oughta:end -->\n", "no oughta section"),
        (
            "<!-- oughta:start -->\nold\n",
            "the oughta section is out of date",
        ),
        (
            "<!-- oughta:end -->\n<!-- oughta:start -->\nold\n",
            "the oughta section is out of date",
        ),
    ] {
        let dir = common::project();
        let p = dir.path();
        write(p, "AGENTS.md", text);
        let (code, out, err) = output(p, &["init"]);
        assert_eq!(code, 0, "{text}: {err}");
        let line =
            format!("AGENTS.md: {state}; left as it is (`oughta init --agents-md yes` writes it).");
        assert!(out.lines().any(|l| l == line), "{text}: {out}");
        let (code, _, err) = output(p, &["init", "--agents-md", "no"]);
        assert_eq!(code, 0, "{text}: {err}");
        assert_eq!(read(p, "AGENTS.md"), text, "unchanged");
        let (code, _, err) = output(p, &["init", "--agents-md", "yes"]);
        assert_eq!(code, 2);
        assert!(err.starts_with("E0802: "), "{err}");
        assert_eq!(read(p, "AGENTS.md"), text, "unchanged");
    }
}
