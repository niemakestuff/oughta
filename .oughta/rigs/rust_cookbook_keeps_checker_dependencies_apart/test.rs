use crate::helpers::agents::*;

#[test]
fn rust_cookbook_keeps_checker_dependencies_apart() {
    let text = help("cookbook/rust_code");
    assert_in_order(
        "cookbook/rust_code",
        &text,
        &[
            "## A checker crate",
            "`syn`",
            "out of the subject's `Cargo.toml`",
            "`.oughta/shared/checker/Cargo.toml`",
            "[workspace]",
            "syn = ",
            "`.oughta/shared/checker/Cargo.lock`",
            "--locked",
        ],
    );
    let line = text
        .lines()
        .find(|l| l.contains("Drilling a Rust rig"))
        .expect("a note on what drilling a Rust rig runs");
    assert_teaches(
        "cookbook/rust_code",
        line,
        &[
            "runs only the Starlark judge",
            "never the Rust checker",
            "self-tests",
            "known-bad source",
            "`test.rs`",
        ],
    );
}
