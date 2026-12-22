use crate::common;
use crate::helpers::spec_behaviors::*;
use common::write;

#[test]
fn spec_targets_each_once_in_spec_order() {
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/top.yaml",
        "intent: x\nzeta:\n  intent: z\n  checked: always\nalpha:\n  intent: a\n  checked: always\n",
    );
    for args in [
        &["run", "alpha", "zeta", "alpha"][..],
        &["run", "zeta", "top", "alpha"][..],
        &["drill", "alpha", "zeta", "alpha"][..],
        &["drill", "zeta", "top", "alpha"][..],
    ] {
        let (_, out, err) = run(p, args);
        let names: Vec<&str> = out
            .lines()
            .filter(|l| !l.starts_with(' '))
            .filter_map(|l| l.split_whitespace().find(|w| *w == "zeta" || *w == "alpha"))
            .collect();
        assert_eq!(names, ["zeta", "alpha"], "{args:?}\n{out}{err}");
    }
}
