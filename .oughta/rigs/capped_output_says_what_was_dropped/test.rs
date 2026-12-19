use crate::common;
use crate::helpers::run::*;
use common::read;

#[test]
fn g09_bounded_resources() {
    // An endless Starlark loop is stopped at the deadline.
    let body =
        "    n = 0\n    for i in range(1000000000):\n        n += i\n    return Verdict.Pass";
    let dir = setup("always", &probe_rig("", body, 300));
    let (_, v, r) = verdict_of(dir.path());
    assert_eq!((v.as_str(), r.as_str()), ("ERROR", "timeout"));
    // Command output and print() keep their last 1 MiB.
    let big = if cfg!(windows) {
        "[\"powershell\", \"-NoProfile\", \"-Command\", \"[Console]::Out.Write('x' * 3000000 + 'END')\"]"
    } else {
        "[\"sh\", \"-c\", \"head -c 3000000 /dev/zero | tr '\\\\0' x; printf END\"]"
    };
    let body = format!(
        "    out = ctx.run_command({big}).value.standard_output\n    print(\"y\" * 2000000)\n    return Verdict.Fail(\"%d %s|%s\" % (len(out), out.endswith(\"END\"), out.splitlines()[0]))"
    );
    let dir = setup("always", &probe_rig("", &body, 30000));
    let (_, v, r) = verdict_of(dir.path());
    assert_eq!(v, "FAIL");
    let (counts, marker) = r.split_once('|').unwrap();
    let parts: Vec<&str> = counts.split(' ').collect();
    let len: usize = parts[0].parse().unwrap();
    assert_eq!(parts[1], "True", "{r}");
    // The last 1 MiB, under a first line saying how much was dropped.
    assert_eq!(len, 1024 * 1024 + marker.len() + 1, "{r}");
    assert_dropped_marker(marker);
    let printed = read(dir.path(), ".oughta/rigs/x/state/last.output");
    let (marker, rest) = printed.split_once('\n').unwrap();
    assert_dropped_marker(marker);
    assert_eq!(rest.len(), 1024 * 1024, "{marker}");
}
