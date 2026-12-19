use crate::common;
use crate::helpers::rig::*;
use common::{setup, write};

#[test]
fn commands_are_found_through_path() {
    let bin = tempfile::tempdir().unwrap();
    if cfg!(windows) {
        // Found through PATHEXT, as `npm` finds `npm.cmd`.
        write(bin.path(), "oughta-hello.cmd", "@echo hello from cmd\r\n");
    } else {
        let f = write(
            bin.path(),
            "oughta-hello",
            "#!/bin/sh\necho hello from cmd\n",
        );
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&f, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        let _ = f;
    }
    let body = "    r = ctx.run_command([\"oughta-hello\"])\n    if not r.is_ok:\n        return Verdict.Fail(r.error.kind)\n    return Verdict.Fail(r.value.standard_output.strip())";
    let dir = setup("always", &probe_rig("", body));
    let path = std::env::join_paths(
        std::iter::once(bin.path().to_path_buf())
            .chain(std::env::split_paths(&std::env::var_os("PATH").unwrap())),
    )
    .unwrap();
    let path = path.to_str().unwrap();
    assert_eq!(
        verdict(dir.path(), &[("PATH", path)]),
        ("FAIL".into(), "hello from cmd".into())
    );
    assert_eq!(verdict(dir.path(), &[]), ("FAIL".into(), "NotFound".into()));
}
