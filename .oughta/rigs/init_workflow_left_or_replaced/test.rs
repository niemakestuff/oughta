use crate::common;
use crate::helpers::init_cli_and_guides::*;
use common::{read, write};

#[test]
fn init_workflow_left_or_replaced() {
    let dir = common::project();
    let p = dir.path();
    stdout(p, &["init", "--ci-setup", "github"]);
    let template = read(p, WORKFLOW);
    let mine = template.replace("oughta drill", "oughta drill -v");
    let left =
        "Left .github/workflows/oughta.yml as it is (`oughta init --ci-setup github` replaces it).";
    for args in [&["init"][..], &["init", "--ci-setup", "none"][..]] {
        write(p, WORKFLOW, &mine);
        let out = stdout(p, args);
        assert_lines("init", &out, &[left]);
        assert_eq!(read(p, WORKFLOW), mine);
    }
    let out = stdout(p, &["init", "--ci-setup", "github"]);
    assert_lines(
        "init",
        &out,
        &[
            "Replaced .github/workflows/oughta.yml: on every push and pull request it runs `oughta drill` on Linux, macOS and Windows.",
        ],
    );
    assert!(!out.contains("Left "), "{out}");
    assert_eq!(read(p, WORKFLOW), template);
}
