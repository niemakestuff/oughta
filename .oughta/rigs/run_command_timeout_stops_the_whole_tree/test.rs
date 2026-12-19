use crate::common;
use crate::helpers::rig::*;
use common::{setup, write};

#[test]
fn run_command_timeout_stops_the_whole_tree() {
    // The command starts a background process that writes late.txt after 2 seconds, then
    // outlives the 1-second timeout; the probe looks for late.txt 4 seconds later.
    let (parent, wait) = if cfg!(windows) {
        (
            "[\"./parent.cmd\"]",
            "[\"ping\", \"-n\", \"5\", \"127.0.0.1\"]",
        )
    } else {
        (
            "[\"sh\", \"-c\", \"(sleep 2; echo late > late.txt) & sleep 30\"]",
            "[\"sleep\", \"4\"]",
        )
    };
    let body = format!(
        "    r = ctx.run_command({parent}, timeout_in_ms = 1000)\n    ctx.run_command({wait})\n    late = ctx.read_file(\"late.txt\")\n    return Verdict.Fail(\"%s %s\" % (r.error.kind, late.is_ok))"
    );
    let dir = setup("always", &probe_rig("", &body));
    let p = dir.path();
    write(
        p,
        "grand.cmd",
        "@ping -n 3 127.0.0.1 >nul\r\n@echo late> late.txt\r\n",
    );
    write(
        p,
        "parent.cmd",
        "@start /b cmd /c grand.cmd\r\n@ping -n 30 127.0.0.1 >nul\r\n",
    );
    assert_eq!(verdict(p, &[]), ("FAIL".into(), "TimedOut False".into()));
}
