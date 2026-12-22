use crate::helpers::agents::*;

#[test]
fn pinning_without_containers() {
    let text = help("cookbook/pinning");
    let at = text
        .find("\n## Pins without containers\n")
        .expect("a section on pins without containers");
    let rest = &text[at + 1..];
    let section = &rest[..rest[3..].find("\n## ").map_or(rest.len(), |n| n + 3)];
    assert_teaches(
        "cookbook/pinning",
        section,
        &[
            "`rust-toolchain.toml`",
            "lockfile",
            "`Cargo.lock`",
            "--locked",
            "Windows",
        ],
    );
}
