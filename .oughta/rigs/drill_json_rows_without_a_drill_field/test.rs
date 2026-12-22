use crate::common;
use crate::helpers::run_behaviors::*;
use common::{human, write};

#[test]
fn drill_json_rows_without_a_drill_field() {
    let dir = project(
        &spec(&[("dp", "always"), ("df", "always"), ("de", "always")], ""),
        &[
            ("dp", DRILL_RIG),
            ("df", &DRILL_RIG.replace("flag.txt", "other.txt")),
            ("de", DRILL_ERROR_RIG),
        ],
    );
    let p = dir.path();
    write(p, "flag.txt", "on\n");
    let args = ["drill", "--drift", "MISSING"];
    let (_, v) = json(p, &args);
    let (_, shown) = human(p, &args);
    for (name, expected) in [("dp", "DRILL PASS"), ("df", "DRILL FAIL"), ("de", "ERROR")] {
        let r = row(&v, name);
        assert!(r.get("drill").is_none(), "{r}");
        // The outcome follows from mismatches and reason alone.
        let outcome = match (r.get("mismatches"), r.get("reason")) {
            (Some(m), None) if m.as_array().unwrap().is_empty() => "DRILL PASS",
            (Some(_), None) => "DRILL FAIL",
            (None, Some(_)) => "ERROR",
            _ => panic!("neither mismatches nor reason alone: {r}"),
        };
        assert_eq!(outcome, expected, "{r}");
        // As human output shows it, on the row's line.
        let line = format!("{outcome} {name} drift");
        assert!(
            shown.lines().any(|l| l
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
                .contains(&line)),
            "no {line:?} in:\n{shown}"
        );
    }
}
