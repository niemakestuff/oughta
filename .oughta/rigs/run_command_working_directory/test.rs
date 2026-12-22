use crate::common;
use crate::helpers::rig_behaviors::*;
use crate::helpers::shared_fixtures::{fixture_project, fixture_rig, readings};
use common::{setup, write};

/// A Starlark expression: what `git config --file marker.cfg --get a.b` prints, run by `ctx` with
/// `options` after the command.
fn marker(ctx: &str, options: &str) -> String {
    format!(
        "{ctx}.run_command([\"git\", \"config\", \"--file\", \"marker.cfg\", \"--get\", \"a.b\"]{options}).value.standard_output.strip()"
    )
}

#[test]
fn run_command_runs_in_its_working_directory() {
    // A script that prints the folder it runs in, given as a path from the project root.
    let program = if cfg!(windows) {
        "tools/where.cmd"
    } else {
        "tools/where"
    };
    let body = format!(
        "    found = [{}, {}, {}, {}]\n    r = ctx.run_command([\"{program}\"], working_directory = \"sub\")\n    found.append(r.value.standard_output.strip().replace(\"\\\\\", \"/\").split(\"/\")[-1])\n    return Verdict.Fail(\" \".join(found))",
        marker("ctx", ""),
        marker("ctx", ", working_directory = None"),
        marker("ctx", ", working_directory = \"sub\""),
        marker("ctx", ", working_directory = \"sub/deeper\""),
    );
    let dir = setup("always", &probe_rig("", &body));
    let p = dir.path();
    write(p, "marker.cfg", "[a]\n\tb = root\n");
    write(p, "sub/marker.cfg", "[a]\n\tb = sub\n");
    write(p, "sub/deeper/marker.cfg", "[a]\n\tb = deeper\n");
    if cfg!(windows) {
        write(p, program, "@cd\r\n");
    } else {
        write(p, program, "#!/bin/sh\npwd\n");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(p.join(program), std::fs::Permissions::from_mode(0o755))
                .unwrap();
        }
    }
    assert_eq!(
        verdict(p, &[]),
        ("FAIL".into(), "root root sub deeper sub".into())
    );

    // A missing folder is Err NotFound, a file Err CouldNotStart.
    let body = "    found = []\n    for folder in [\"nope\", \"sub/nope\", \"marker.cfg\"]:\n        r = ctx.run_command([\"git\", \"--version\"], working_directory = folder)\n        found.append(\"%s: %s\" % (r.error.kind, r.error.message))\n    return Verdict.Fail(\"; \".join(found))";
    let dir = setup("always", &probe_rig("", body));
    write(dir.path(), "marker.cfg", "[a]\n\tb = root\n");
    assert_eq!(
        verdict(dir.path(), &[]),
        (
            "FAIL".into(),
            "NotFound: working directory `nope` not found; NotFound: working directory `sub/nope` not found; CouldNotStart: working directory `marker.cfg` is not a folder".into()
        )
    );

    // `..` and absolute paths are ERROR, worded like ctx.read_file's.
    let absolute = if cfg!(windows) { "C:/Windows" } else { "/tmp" };
    for folder in ["..", "sub/../..", absolute] {
        assert_error(
            &probe_rig(
                "",
                &format!(
                    "    ctx.run_command([\"git\", \"--version\"], working_directory = \"{folder}\")\n    return Verdict.Pass"
                ),
            ),
            &format!(
                "ctx.run_command takes a working_directory relative to the project root, without `..`: `{folder}`"
            ),
        );
    }

    // A context for a subject_root runs commands in folders under it.
    let subject = tempfile::tempdir().unwrap();
    write(subject.path(), "sub/marker.cfg", "[a]\n\tb = subject\n");
    let body = format!(
        "    other = ctx.create_context_for_rig(\"x\", subject_root = SUBJECT)\n    return Verdict.Fail({})",
        marker("other", ", working_directory = \"sub\"")
    );
    let dir = setup("always", &probe_rig(", SUBJECT: str", &body));
    let subject_root = subject.path().to_str().unwrap();
    assert_eq!(
        verdict(dir.path(), &[("SUBJECT", subject_root)]),
        ("FAIL".into(), "subject".into())
    );

    // So does the context that creates a shared fixture.
    let star = format!(
        "def create_marker(ctx: SharedFixtureContext) -> str:\n    return {}\n\nMARKER = SharedFixture(create_marker, timeout_in_ms = 30000)\n",
        marker("ctx", ", working_directory = \"sub\"")
    );
    let rig = fixture_rig("marker.star", "MARKER", "Verdict.Fail(value)", 30000);
    let dir = fixture_project(
        &[("a", &rig)],
        &[
            (".oughta/shared/marker.star", &star),
            ("sub/marker.cfg", "[a]\n\tb = fixture\n"),
        ],
    );
    let (_, found) = readings(dir.path(), &[]);
    assert_eq!(found["a"], ("FAIL".into(), "fixture".into()));
}
