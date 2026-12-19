use crate::common;
use crate::helpers::rig::*;
use common::{lock, unlocked, write};

#[test]
fn rig_files_with_any_line_endings_run() {
    let rig = format!(
        "load(\"lib/h.star\", \"H\")\n{PASS_PROBE}\ndef main() -> Rig:\n    return Rig().set_probe(probe)\n"
    )
    .replace("return Verdict.Pass", "return Verdict.Fail(H)")
    .replace('\n', "\r\n");
    let dir = unlocked("always", &rig);
    let p = dir.path();
    write(p, ".oughta/rigs/x/lib/h.star", "H = \"crlf\"\r\n");
    assert_eq!(lock(p, &["x"]).0, 0);
    assert_eq!(verdict(p, &[]), ("FAIL".into(), "crlf".into()));
}
