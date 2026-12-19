use crate::common;
use crate::helpers::init_cli_and_guides::*;
use common::{output, write};

#[test]
fn long_chain_rig_is_broken_not_a_crash() {
    // 1000 links load, lock and read.
    let dir = nested_project(
        "",
        &format!(
            "    x = 1{}
",
            " + 1".repeat(999)
        ),
    );
    let p = dir.path();
    let (code, out, err) = output(p, &["lock"]);
    assert_eq!(code, 0, "{out}{err}");
    let (code, out, err) = output(p, &["run"]);
    assert_eq!(code, 0, "{out}{err}");
    // 100000 of them, of any kind, are BROKEN, naming the file and line.
    let elifs = format!(
        "    if True:
        x = 0
{}",
        "    elif True:
        x = 1
"
        .repeat(100_000)
    );
    for body in [
        format!(
            "    x = 1{}
",
            " + 1".repeat(100_000)
        ),
        format!(
            "    x = {}1
",
            "- ".repeat(100_000)
        ),
        format!(
            "    x = ctx{}
",
            ".y".repeat(100_000)
        ),
        format!(
            "    x = str{}
",
            "(1)".repeat(100_000)
        ),
        elifs,
    ] {
        let dir = nested_project("", &body);
        let line = nested_status(dir.path());
        assert!(line.starts_with("! BROKEN"), "{line}");
        assert!(line.contains(".oughta/rigs/nested/rig.star:"), "{line}");
        assert!(line.contains(TOO_LONG), "{line}");
    }

    // A loaded file is checked the same way.
    let dir = nested_project("load(\"lib/long.star\", \"long\")\n", "    x = long\n");
    let p = dir.path();
    write(
        p,
        ".oughta/rigs/nested/lib/long.star",
        &format!("long = 1{}\n", " + 1".repeat(100_000)),
    );
    let line = nested_status(p);
    assert!(line.starts_with("! BROKEN"), "{line}");
    assert!(
        line.contains(&format!(".oughta/rigs/nested/lib/long.star:1: {TOO_LONG}")),
        "{line}"
    );
}
