use crate::common;
use crate::helpers::state::*;
use common::{PASSING_RIG, lock, oughta, write};

#[test]
fn failed_state_write_keeps_other_readings() {
    let dir = common::project();
    let p = dir.path();
    let names: Vec<String> = (1..=8).map(|n| format!("a{n}")).collect();
    let mut spec = String::from(
        "intent: t
",
    );
    for name in names.iter().chain([&"z".to_string(), &"y".to_string()]) {
        spec.push_str(&format!(
            "{name}:
  intent: {name}.
  checked: always
"
        ));
        write(p, &format!(".oughta/rigs/{name}/rig.star"), PASSING_RIG);
    }
    write(p, "oughts/t.yaml", &spec);
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    // z's and y's last.json can't be written: a folder is in the way.
    for name in ["z", "y"] {
        std::fs::create_dir_all(p.join(format!(".oughta/rigs/{name}/state/last.json"))).unwrap();
    }
    // Every time, it names z's last.json, the file it couldn't write of the first such ought in
    // the spec (the root may show canonicalized), whichever order they were written in.
    let path = [".oughta", "rigs", "z", "state", "last.json"].join(std::path::MAIN_SEPARATOR_STR);
    for _ in 0..4 {
        let out = oughta(p).arg("run").output().unwrap();
        let err = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(2), "{err}");
        assert!(err.starts_with("E0104: "), "{err}");
        assert!(
            err.contains(&format!("{}{path}: ", std::path::MAIN_SEPARATOR)),
            "{err}"
        );
    }
    // Every reading that could be written was.
    for name in &names {
        let last = json_file(p, &format!(".oughta/rigs/{name}/state/last.json"));
        assert_eq!(last["verdict"], "PASS", "{name}");
    }
}
