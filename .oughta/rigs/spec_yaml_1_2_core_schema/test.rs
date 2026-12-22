use crate::common;
use common::{status_json, write};

#[test]
fn spec_yaml_1_2_core_schema() {
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/a.yaml",
        "intent: yes\nb:\n  intent: no\n  checked: on\nc:\n  intent: off\n  checked: always\n  wip: True\nd:\n  intent: y\n  checked: always\n  wip: FALSE\ne:\n  intent: n\n  checked: always\n  wip: TRUE\nf:\n  intent: x\n  checked: always\n  wip: False\n",
    );
    let s = status_json(p);
    assert_eq!(s["a"]["intent"], "yes");
    assert_eq!(s["b"]["intent"], "no");
    assert_eq!(s["b"]["checked"], "on");
    assert_eq!(s["c"]["intent"], "off");
    for (name, drift) in [
        ("c", "WIP"),
        ("d", "MISSING"),
        ("e", "WIP"),
        ("f", "MISSING"),
    ] {
        assert_eq!(s[name]["drift"], drift, "{name}");
    }
}

#[test]
fn yaml_1_2_booleans_and_wip_propagation() {
    let out = crate::helpers::spec::status_ok(&[(
        "oughts/a.yaml",
        "intent: NO\nb:\n  intent: y\n  wip: true\n  c:\n    intent: z\n    checked: always\nd:\n  intent: w\n  checked: always\n  wip: true\n",
    )]);
    assert!(
        out.contains("c  (via b)") || out.contains("c (via b)"),
        "{out}"
    );
    assert!(out.contains("- WIP      a"), "{out}");
}
