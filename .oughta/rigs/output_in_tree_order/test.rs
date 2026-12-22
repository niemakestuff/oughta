use crate::common;
use crate::helpers::spec_tree::*;
use common::{oughta, write};

#[test]
fn output_in_tree_order() {
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/d.yaml",
        "intent: D.\nzeta:\n  intent: Z.\n  checked: always\nalpha:\n  intent: A.\n  checked: always\n",
    );
    write(p, "oughts/b.yaml", "intent: B.\nchecked: always\n");
    write(p, "oughts/a/z.yaml", "intent: Z.\nchecked: always\n");
    write(p, "oughts/a/c.yaml", "intent: C.\nchecked: always\n");
    let names: Vec<String> = entries(p, &[])
        .iter()
        .map(|e| e["name"].as_str().unwrap().to_string())
        .collect();
    assert_eq!(names, ["a", "c", "z", "b", "d", "zeta", "alpha"]);
    let out = oughta(p).arg("status").output().unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    let at = |name: &str| {
        text.lines()
            .position(|l| l.split_whitespace().any(|w| w == name))
            .unwrap()
    };
    assert!(
        at("a") < at("c") && at("c") < at("z") && at("z") < at("b"),
        "{text}"
    );
    assert!(at("d") < at("zeta") && at("zeta") < at("alpha"), "{text}");
}
