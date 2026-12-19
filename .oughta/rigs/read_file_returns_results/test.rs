use crate::common;
use crate::helpers::rig::*;
use common::{setup, write};

#[test]
fn read_file_returns_results() {
    let body = "    out = []\n    for path in [\"data/a.txt\", \"data/missing.txt\", \"data\", \"data/binary.bin\"]:\n        r = ctx.read_file(path)\n        out.append(r.value.strip() if r.is_ok else r.error.kind)\n    return Verdict.Fail(\" \".join(out))";
    let dir = setup("always", &probe_rig("", body));
    let p = dir.path();
    write(p, "data/a.txt", "text\n");
    std::fs::write(p.join("data/binary.bin"), [0xff, 0xfe, 0x00, 0x80]).unwrap();
    assert_eq!(
        verdict(p, &[]),
        (
            "FAIL".into(),
            "text NotFound CouldNotStart CouldNotStart".into()
        )
    );
    // A path leaving the project root is a bug: ERROR.
    let outside = if cfg!(windows) {
        "C:/x.txt"
    } else {
        "/etc/hosts"
    };
    for path in ["../x.txt", outside] {
        let dir = setup(
            "always",
            &probe_rig(
                "",
                &format!("    r = ctx.read_file(\"{path}\")\n    return Verdict.Pass"),
            ),
        );
        assert_eq!(verdict(dir.path(), &[]).0, "ERROR", "{path}");
    }
}
