use crate::common;
use crate::helpers::docs_behaviors::*;
use common::{output, write};

#[test]
fn init_diff_marks_lines() {
    let dir = common::project();
    let p = dir.path();
    write(p, WORKFLOW, "name: mine\non:\n  push:\n");
    let (_, out, _) = output(p, &["init"]);
    let lines: Vec<&str> = out.lines().collect();
    let at = lines
        .iter()
        .position(|l| {
            *l == ".github/workflows/oughta.yml differs from the one this oughta writes (- yours, + this version's):"
        })
        .unwrap_or_else(|| panic!("no diff header:\n{out}"));
    assert_eq!(lines[at + 1], "- name: mine");
    assert_eq!(lines[at + 2], "+ name: oughta");
    assert_eq!(lines[at + 3], "+ ");
    assert_eq!(lines[at + 4], "+ permissions:");
    assert_eq!(lines[at + 5], "+   contents: read");
    assert_eq!(lines[at + 6], "+ ");
    assert_eq!(lines[at + 7], "  on:");
    assert_eq!(lines[at + 8], "    push:");
    assert!(
        out.contains(
            "Left .github/workflows/oughta.yml as it is (`oughta init --ci-setup github` replaces it).\n"
        ),
        "{out}"
    );
}
