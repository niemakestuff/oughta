use crate::common;
use crate::helpers::design_and_mechanisms::*;
use common::{oughta, read};
use std::time::Duration;

#[test]
fn state_written_atomically() {
    // Every reading prints and stores something new, so an overwritten file shows.
    let dir = locked(&[(
        "x",
        "always",
        &probe_rig(
            "[int]",
            "    print(str(ctx.current_time.unix_time_in_ms))\n    ctx.write_store(ctx.current_time.unix_time_in_ms)\n    return Verdict.Pass",
        ),
    )]);
    let p = dir.path();
    oughta(p).arg("run").assert().success();
    let state = p.join(".oughta/rigs/x/state");
    let mut names: Vec<String> = std::fs::read_dir(&state)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    assert_eq!(
        names,
        [
            ".guard",
            "history.jsonl",
            "last.json",
            "last.output",
            "store.json"
        ],
        "no temporary file is left"
    );
    // Each file is written as FILE.tmp, then renamed: when that can't be written, the run fails
    // with E0104 and the old FILE stays whole.
    for file in ["last.json", "last.output", "store.json"] {
        let before = read(p, &format!(".oughta/rigs/x/state/{file}"));
        let tmp = state.join(format!("{file}.tmp"));
        std::fs::create_dir(&tmp).unwrap();
        std::thread::sleep(Duration::from_millis(5));
        let out = oughta(p).arg("run").output().unwrap();
        assert_eq!(out.status.code(), Some(2), "{file}");
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(
            err.starts_with("E0104") && err.contains(&format!("{file}.tmp")),
            "{file}: {err}"
        );
        assert_eq!(
            read(p, &format!(".oughta/rigs/x/state/{file}")),
            before,
            "{file}"
        );
        std::fs::remove_dir(&tmp).unwrap();
    }
}
