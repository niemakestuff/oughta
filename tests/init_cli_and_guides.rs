//! What `oughta init` says, how the command line refuses what it can't do, the order audit logs
//! are checked in, the release and dependency policy, and what the guide and reference pages
//! teach.

#[path = "../.oughta/shared/rust/common.rs"]
mod common;
#[path = "../.oughta/shared/rust/helpers/init_cli_and_guides.rs"]
mod helpers;

use helpers::*;

use common::{output, write};

// ---------------------------------------------------------------------------------------------
// oughta init

// ---------------------------------------------------------------------------------------------
// The command line

#[test]
fn rig_nesting_limit_is_100_levels() {
    // 100 levels (one indentation level and 99 brackets) loads, locks and reads.
    let dir = nested_project("", &brackets(99));
    let p = dir.path();
    let (code, out, err) = output(p, &["lock"]);
    assert_eq!(code, 0, "{out}{err}");
    let (code, out, err) = output(p, &["run"]);
    assert_eq!(code, 0, "{out}{err}");
    assert!(out.starts_with("✓ PASS     nested"), "{out}");

    // 101 levels from brackets is BROKEN, naming the file and line.
    let dir = nested_project("", &brackets(100));
    let line = nested_status(dir.path());
    assert!(line.starts_with("! BROKEN"), "{line}");
    assert!(
        line.ends_with(&format!(".oughta/rigs/nested/rig.star:2: {TOO_DEEP}")),
        "{line}"
    );

    // Indentation counts too: the probe's body and 100 nested blocks.
    let mut body = String::new();
    for level in 1..=100 {
        body.push_str(&format!("{}if True:\n", "    ".repeat(level)));
    }
    body.push_str(&format!("{}x = 1\n", "    ".repeat(101)));
    let dir = nested_project("", &body);
    let line = nested_status(dir.path());
    assert!(line.starts_with("! BROKEN"), "{line}");
    assert!(line.contains(TOO_DEEP), "{line}");

    // Brackets in strings and comments don't count.
    let deep = "(".repeat(200);
    let body = format!("    x = \"{deep}\"  # {deep}\n    y = '''\n{deep}\n'''\n");
    let dir = nested_project("", &body);
    let (code, out, err) = output(dir.path(), &["lock"]);
    assert_eq!(code, 0, "{out}{err}");
}

#[test]
fn deep_rig_is_broken_not_a_crash() {
    let depth = 100_000;
    let dir = nested_project("", &brackets(depth));
    let p = dir.path();
    let line = nested_status(p);
    assert!(line.starts_with("! BROKEN"), "{line}");
    assert!(line.contains(TOO_DEEP), "{line}");
    let (code, out, err) = output(p, &["run", "--skip-cue", "--drift", "MISSING"]);
    assert_eq!(code, 1, "{out}{err}");
    let (code, out, err) = output(p, &["drill"]);
    assert_eq!(code, 1, "{out}{err}");

    // A loaded file is checked the same way.
    let dir = nested_project("load(\"lib/deep.star\", \"deep\")\n", "    x = deep\n");
    let p = dir.path();
    write(
        p,
        ".oughta/rigs/nested/lib/deep.star",
        &format!("deep = {}{}\n", "[".repeat(depth), "]".repeat(depth)),
    );
    let line = nested_status(p);
    assert!(line.starts_with("! BROKEN"), "{line}");
    assert!(
        line.contains(&format!(".oughta/rigs/nested/lib/deep.star:1: {TOO_DEEP}")),
        "{line}"
    );
}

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

// ---------------------------------------------------------------------------------------------
// Audit logs

// ---------------------------------------------------------------------------------------------
// Release and dependencies

// ---------------------------------------------------------------------------------------------
// The guide and reference pages
