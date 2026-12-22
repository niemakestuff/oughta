use crate::common;
use crate::helpers::run_behaviors::*;
use common::{PASSING_RIG, write};

#[test]
fn run_json_row_common_fields() {
    let dir = project(
        &spec(
            &[
                ("x", "always"),
                ("y", "always"),
                ("n", "when asked"),
                ("m", "always"),
            ],
            "",
        ),
        &[
            ("x", PASSING_RIG),
            ("y", &fail_rig("bad")),
            ("n", &cue_rig("    return Verdict.Pass")),
            ("m", PASSING_RIG),
            ("d", DRILL_RIG),
        ],
    );
    let p = dir.path();
    locked(p, &["x", "y", "n"]);
    let (_, v) = json(p, &["run"]);
    let common = ["name", "drift", "passing", "result"];
    let expect = [
        ("x", true, "read"),
        ("y", false, "read"),
        ("n", false, "skipped"),
        ("m", false, "not_run"),
    ];
    for (name, passing, result) in expect {
        let r = row(&v, name);
        assert_eq!(keys(r)[..4], common, "{r}");
        assert_eq!(r["passing"], passing, "{r}");
        assert_eq!(r["result"], result, "{r}");
    }
    // Drilled rows.
    write(p, "flag.txt", "on\n");
    let (_, v) = json(p, &["drill", "x"]);
    assert_eq!(row(&v, "x")["result"], "read", "{v}");
    write(
        p,
        "oughts/t.yaml",
        &spec(&[("x", "always"), ("d", "always")], ""),
    );
    let (_, v) = json(p, &["drill", "d", "--drift", "MISSING"]);
    let r = row(&v, "d");
    assert_eq!(keys(r)[..4], common, "{r}");
    assert_eq!(
        (r["passing"].as_bool(), r["result"].as_str()),
        (Some(false), Some("drilled"))
    );
    // Busy rows: another run holds the ought.
    let held = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(p.join(".oughta/rigs/x/state/.guard"))
        .unwrap();
    held.lock().unwrap();
    let (_, v) = json(p, &["run", "x"]);
    let r = row(&v, "x");
    assert_eq!(keys(r)[..4], common, "{r}");
    assert_eq!(
        (r["passing"].as_bool(), r["result"].as_str()),
        (Some(true), Some("busy"))
    );
    held.unlock().unwrap();
}
