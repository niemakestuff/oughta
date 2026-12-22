use crate::common;
use common::{PASSING_RIG, human, json, lock, write};
use serde_json::Value;

#[test]
fn drift_flag_reads_only_runnable_statuses() {
    let dir = common::project();
    let p = dir.path();
    let spec = "intent: t\nok:\n  intent: Ok.\n  checked: always\nstale:\n  intent: Stale.\n  checked: always\nmodified:\n  intent: Modified.\n  checked: always\n";
    write(p, "oughts/t.yaml", spec);
    for name in ["ok", "stale", "modified"] {
        write(p, &format!(".oughta/rigs/{name}/rig.star"), PASSING_RIG);
    }
    assert_eq!(lock(p, &[]).0, 0);
    write(
        p,
        "oughts/t.yaml",
        &(spec.replace("Stale.", "Stale, changed.")
            + "missing:\n  intent: Missing.\n  checked: always\nnorig:\n  intent: No rig.\n  checked: always\n"),
    );
    write(p, ".oughta/rigs/missing/rig.star", PASSING_RIG);
    write(
        p,
        ".oughta/rigs/modified/rig.star",
        &format!("{PASSING_RIG}# edited\n"),
    );
    let read_ones = |v: &Value| -> Vec<String> {
        v["oughts"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|r| r["result"] == "read")
            .map(|r| r["name"].as_str().unwrap().to_string())
            .collect()
    };
    for command in ["run", "drill"] {
        let (code, v) = json(p, &[command]);
        assert_eq!((code, read_ones(&v)), (1, vec!["ok".to_string()]), "{v}");
        for (drift, also) in [
            ("STALE", &["stale"][..]),
            ("MODIFIED", &["modified"][..]),
            ("MISSING", &["missing"][..]),
            ("stale,modified", &["stale", "modified"][..]),
        ] {
            let (code, v) = json(p, &[command, "--drift", drift]);
            let mut expected = vec!["ok".to_string()];
            expected.extend(also.iter().map(|s| s.to_string()));
            // Drift still counts as not passing.
            assert_eq!(
                (code, read_ones(&v)),
                (1, expected),
                "{command} {drift}: {v}"
            );
        }
        // Selected, but with no rig folder: says what to build.
        let (_, out) = human(p, &[command, "norig", "--drift", "MISSING"]);
        assert!(out.contains("Build .oughta/rigs/norig/rig.star"), "{out}");
        for drift in [
            "WIP",
            "BROKEN",
            "ORPHAN",
            "missing,orphan",
            "OK",
            "ok,stale",
        ] {
            let (code, out) = human(p, &[command, "--drift", drift]);
            assert_eq!(code, 2, "{command} --drift {drift}: {out}");
            assert!(out.starts_with("E0106"), "{out}");
        }
    }
}
