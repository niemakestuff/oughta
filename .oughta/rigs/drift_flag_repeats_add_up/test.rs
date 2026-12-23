use crate::common;
use common::{output, write};

#[test]
fn drift_flag_repeats_add_up() {
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/app.yaml",
        "intent: app\n\nbuilt:\n  intent: built\n  checked: always\n\nplanned:\n  intent: planned\n  checked: always\n  wip: true\n\nother:\n  intent: other\n  checked: always\n",
    );
    write(p, ".oughta/rigs/other/rig.star", common::PASSING_RIG);
    common::lock(p, &["other"]);
    let (code, joined, err) = output(p, &["status", "--drift", "missing,wip", "--format", "json"]);
    assert_eq!(code, 0, "{err}");
    let (code, repeated, err) = output(
        p,
        &[
            "status", "--drift", "missing", "--drift", "wip", "--format", "json",
        ],
    );
    assert_eq!(code, 0, "{err}");
    assert_eq!(repeated, joined);
    for name in ["\"built\"", "\"planned\""] {
        assert!(repeated.contains(name), "{name}: {repeated}");
    }
    assert!(!repeated.contains("\"other\""), "{repeated}");
    // run and drill: the oughts they select, as their rows' names.
    let names = |args: &[&str]| -> Vec<String> {
        let (_, text, err) = output(p, &[args, &["--format", "json"]].concat());
        let v: serde_json::Value =
            serde_json::from_str(&text).unwrap_or_else(|_| panic!("{args:?}: {text}{err}"));
        v["oughts"]
            .as_array()
            .unwrap()
            .iter()
            .map(|o| o["name"].as_str().unwrap().to_string())
            .collect()
    };
    for command in [&["run", "--skip-cue"][..], &["drill"]] {
        let joined = names(&[command, &["--drift", "missing,stale"]].concat());
        let repeated = names(&[command, &["--drift", "missing", "--drift", "stale"]].concat());
        assert_eq!(repeated, joined, "{command:?}");
        assert!(
            repeated.iter().any(|n| n == "built"),
            "{command:?}: {repeated:?}"
        );
    }
    for command in ["status", "run", "drill"] {
        for bad in ["", "missing,", ",missing"] {
            let (code, out, err) = output(p, &[command, "--drift", bad]);
            assert_eq!(
                (code, out.as_str()),
                (2, ""),
                "{command} --drift {bad:?}: {err}"
            );
            assert!(
                err.starts_with("error: "),
                "{command} --drift {bad:?}: {err}"
            );
        }
    }
}
