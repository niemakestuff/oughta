use crate::common;
use crate::helpers::rig::*;
use common::{oughta, setup, write};

#[test]
fn commands_run_in_the_project_root_with_stdin_closed() {
    // `git config --file` reads a path relative to the working directory, and
    // `git hash-object --stdin` reads standard input to its end.
    let body = "    a = ctx.run_command([\"git\", \"config\", \"--file\", \"marker.cfg\", \"--get\", \"a.b\"])\n    b = ctx.run_command([\"git\", \"hash-object\", \"--stdin\"], timeout_in_ms = 10000)\n    return Verdict.Fail(\"%s %s\" % (a.value.standard_output.strip(), b.value.standard_output.strip()))";
    let dir = setup("always", &probe_rig("", body));
    let p = dir.path();
    write(p, "marker.cfg", "[a]\n\tb = here\n");
    let empty_blob = "e69de29bb2d1d6434b8b29ae775ad8c2e48c5391";
    assert_eq!(
        verdict(p, &[]),
        ("FAIL".into(), format!("here {empty_blob}"))
    );
    // Started from a subfolder, oughta still runs commands in the project root.
    write(p, "sub/marker.cfg", "[a]\n\tb = in-sub\n");
    let (_, row) = run_x(&p.join("sub"), &[], &[]);
    assert_eq!(row["reason"], format!("here {empty_blob}"), "{row}");
    // Closed, not oughta's own: input given to oughta never reaches the command.
    let out = oughta(p)
        .args(["run", "--format", "json"])
        .write_stdin("not for the command")
        .output()
        .unwrap();
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap_or_else(|_| {
        panic!("no json: {}", String::from_utf8_lossy(&out.stderr));
    });
    let row = &v["oughts"][0];
    assert_eq!(row["name"], "x", "{v}");
    assert_eq!(row["reason"], format!("here {empty_blob}"), "{row}");
}
