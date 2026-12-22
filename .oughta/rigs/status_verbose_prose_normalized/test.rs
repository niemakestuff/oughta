use crate::common;
use crate::helpers::drift_behaviors::*;
use common::write;

#[test]
fn status_verbose_prose_normalized() {
    let dir = locked_project();
    let p = dir.path();
    write(
        p,
        "oughts/top.yaml",
        &spec_with("First thing.", ">\n    First\n      thing.").replacen(
            "checked: always",
            "checked: >\n    always",
            1,
        ),
    );
    write(
        p,
        "oughts/dir/inner.yaml",
        "intent: Inner.\nthree:\n  intent: Third.\n  checked: always\n",
    );
    let (code, out, err) = cmd(p, &["status", "-v"]);
    assert_eq!(code, 0, "{err}");
    let lines: Vec<&str> = out.lines().collect();
    let at = |name: &str| {
        lines
            .iter()
            .position(|l| l.split_whitespace().nth(2) == Some(name))
            .unwrap_or_else(|| panic!("{name}:\n{out}"))
    };
    let one = at("one");
    assert_eq!(lines[one + 1].trim(), "intent: First thing.", "{out}");
    assert_eq!(lines[one + 2].trim(), "checked: always", "{out}");
    let d = at("dir");
    assert!(!lines[d + 1].trim().starts_with("intent:"), "{out}");
    assert_eq!(lines[at("inner") + 1].trim(), "intent: Inner.", "{out}");
}
