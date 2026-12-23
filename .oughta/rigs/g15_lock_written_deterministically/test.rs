use crate::common;
use common::{PASSING_RIG, lock, read, write};

const ALPHA: &str = "alpha:\n  intent: Alpha thing.\n  checked: always\n";
const ZETA: &str = "zeta:\n  intent: Zeta thing.\n  checked: always\n";

#[test]
fn g15_lock_written_deterministically() {
    let dir = common::project();
    let p = dir.path();
    write(p, ".oughta/rigs/zeta/rig.star", PASSING_RIG);
    write(p, ".oughta/rigs/alpha/rig.star", PASSING_RIG);
    // Whatever the spec order, and whichever file an ought is in, the lock is the same bytes,
    // sorted by name.
    let mut first: Option<String> = None;
    for (files, spec_order) in [
        (
            vec![("oughts/top.yaml", format!("intent: top\n{ZETA}{ALPHA}"))],
            ["zeta", "alpha"],
        ),
        (
            vec![("oughts/top.yaml", format!("intent: top\n{ALPHA}{ZETA}"))],
            ["alpha", "zeta"],
        ),
        (
            // oughts/a/ loads before oughts/top.yaml.
            vec![
                ("oughts/top.yaml", format!("intent: top\n{ALPHA}")),
                (
                    "oughts/a/zeta.yaml",
                    "intent: Zeta thing.\nchecked: always\n".to_string(),
                ),
            ],
            ["zeta", "alpha"],
        ),
    ] {
        for (rel, text) in &files {
            write(p, rel, text);
        }
        let out = common::oughta(p)
            .args(["status", "--format", "json"])
            .output()
            .unwrap();
        let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
        let listed: Vec<&str> = v["oughts"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|o| o["name"].as_str())
            .filter(|n| spec_order.contains(n))
            .collect();
        assert_eq!(listed, spec_order, "the spec order");
        let (code, out) = lock(p, &[]);
        assert_eq!(code, 0, "{out}");
        let text = read(p, ".oughta/oughta.lock");
        match &first {
            None => {
                assert!(
                    text.find("  alpha:").unwrap() < text.find("  zeta:").unwrap(),
                    "{text}"
                );
                first = Some(text);
            }
            Some(first) => assert_eq!(&text, first, "{spec_order:?}"),
        }
    }
    for line in first.unwrap().lines().skip(2) {
        assert_eq!(
            line.matches(':').count(),
            if line.contains("sha256") { 2 } else { 1 },
            "{line}"
        );
    }
}
