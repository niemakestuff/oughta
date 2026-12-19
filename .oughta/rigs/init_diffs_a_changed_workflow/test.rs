use crate::common;
use crate::helpers::init::*;
use common::{oughta, read, write};
use predicates::str::contains;

#[test]
fn init_diffs_a_differing_workflow_and_replaces_it_only_with_the_flag() {
    let fresh = common::project();
    oughta(fresh.path())
        .args(["init", "--ci-setup", "github"])
        .assert()
        .success();
    let template = read(fresh.path(), WORKFLOW);

    let dir = common::project();
    let p = dir.path();
    let mine = template.replace("oughta drill", "oughta drill -v");
    write(p, WORKFLOW, &mine);
    for args in [&["init"][..], &["init", "--ci-setup", "none"][..]] {
        oughta(p)
            .args(args)
            .assert()
            .success()
            .stdout(contains("-       - run: oughta drill -v"))
            .stdout(contains("+       - run: oughta drill\n"))
            .stdout(contains("--ci-setup github"));
        assert_eq!(read(p, WORKFLOW), mine);
    }
    oughta(p)
        .args(["init", "--ci-setup", "github"])
        .assert()
        .success();
    assert_eq!(read(p, WORKFLOW), template);
}
