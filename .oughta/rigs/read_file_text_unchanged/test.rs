use crate::common;
use crate::helpers::rig_checks::*;
use common::setup;

#[test]
fn read_file_text_unchanged() {
    let dir = setup(
        "always",
        &probe_rig(
            "",
            "    t = ctx.read_file(\"data.txt\").value\n    return Verdict.Fail(\"%d %s\" % (len(t), t.endswith(\"\\r\\n\")))",
        ),
    );
    let p = dir.path();
    std::fs::write(p.join("data.txt"), b"\xef\xbb\xbfa\r\nb\r\n").unwrap();
    // The byte order mark is one character; both CRLFs are kept.
    assert_eq!(verdict(p, &[]), ("FAIL".into(), "7 True".into()));
}
