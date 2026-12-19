use crate::common;
use crate::helpers::rig::*;
use common::{lock, unlocked, write};

#[test]
fn rig_files_with_a_byte_order_mark_run() {
    // Windows tools such as PowerShell 5.1's Set-Content -Encoding utf8 start files with one.
    let rig = format!(
        "\u{feff}load(\"lib/h.star\", \"H\")\n{PASS_PROBE}\ndef main() -> Rig:\n    return Rig().set_probe(probe)\n"
    )
    .replace("return Verdict.Pass", "return Verdict.Fail(H)");
    let dir = unlocked("always", &rig);
    let p = dir.path();
    write(p, ".oughta/rigs/x/lib/h.star", "\u{feff}H = \"bom\"\r\n");
    let (code, out) = lock(p, &["x"]);
    assert_eq!(code, 0, "{out}");
    assert_eq!(verdict(p, &[]), ("FAIL".into(), "bom".into()));
}
