use crate::common;
use common::{output, read, write};

#[test]
fn init_new_project_refuses_unmatched_markers() {
    for text in [
        "<!-- oughta:start -->\nold\n",
        "x\n<!-- oughta:end -->\n",
        "<!-- oughta:end -->\n<!-- oughta:start -->\nold\n",
    ] {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path();
        write(p, "AGENTS.md", text);
        let (code, out, err) = output(p, &["init"]);
        assert_eq!(code, 2, "{text}: {out}");
        assert!(err.starts_with("E0802: "), "{text}: {err}");
        assert_eq!(
            out,
            "Created oughts/\nCreated .oughta/\nCreated .oughta/rigs/\nCreated .oughta/shared/\nCreated .oughta/audits/\nCreated .oughta/.gitignore (keeps rig state and run.lock out of git)\n",
            "{text}: nothing about CI"
        );
        assert_eq!(read(p, "AGENTS.md"), text, "unchanged");
        assert!(!p.join(".github").exists(), "no workflow");
    }
}
