use crate::common;
use crate::helpers::rig::*;
use common::setup;

#[test]
fn rigs_get_the_root_without_the_verbatim_prefix() {
    let print = if cfg!(windows) {
        r#"["cmd", "/C", "echo %OUGHTA_IS_RUNNING%"]"#
    } else {
        r#"["sh", "-c", "echo \"$OUGHTA_IS_RUNNING\""]"#
    };
    let body = format!(
        "    out = ctx.run_command({print}).value.standard_output\n    return Verdict.Fail(out.strip())"
    );
    let dir = setup("always", &probe_rig("", &body));
    let (_, reason) = verdict(dir.path(), &[]);
    // The canonical root; on Windows, canonicalize gives the verbatim form \\?\C:\....
    let canonical = std::fs::canonicalize(dir.path()).unwrap();
    let canonical = canonical.to_str().unwrap();
    let expected = canonical.strip_prefix(r"\\?\").unwrap_or(canonical);
    assert!(!reason.starts_with(r"\\?\"), "{reason}");
    assert_eq!(reason, expected);
}
