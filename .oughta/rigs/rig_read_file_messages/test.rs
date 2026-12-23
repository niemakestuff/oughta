use crate::common;
use crate::helpers::rig_behaviors::*;
use common::setup;

#[test]
fn rig_read_file_messages() {
    let body = "    out = [str(len(ctx.read_file(\"data/exact.txt\").value))]\n    for path in [\"data/missing.txt\", \"data/binary.bin\", \"data/huge.txt\", \"data\"]:\n        out.append(ctx.read_file(path).error.message)\n    return Verdict.Fail(\" | \".join(out))";
    let dir = setup("always", &probe_rig("", body));
    let p = dir.path();
    std::fs::create_dir_all(p.join("data")).unwrap();
    std::fs::write(p.join("data/binary.bin"), [0xff, 0xfe, 0x00, 0x80]).unwrap();
    // One byte over the cap, and exactly at it, which is still read.
    std::fs::write(p.join("data/huge.txt"), vec![b'a'; 16 * 1024 * 1024 + 1]).unwrap();
    std::fs::write(p.join("data/exact.txt"), vec![b'a'; 16 * 1024 * 1024]).unwrap();
    let (v, reason) = verdict(p, &[]);
    assert_eq!(v, "FAIL");
    assert!(
        reason.starts_with(
            "16777216 | data/missing.txt not found | data/binary.bin is not UTF-8 text | data/huge.txt is larger than 16 MiB | couldn't read data: "
        ),
        "{reason}"
    );
    // The OS error follows, in the OS's own words.
    let os_error = reason.split("couldn't read data: ").nth(1).unwrap_or("");
    assert!(!os_error.trim().is_empty(), "{reason}");
    assert_error(
        &probe_rig(
            "",
            "    ctx.read_file(\"../x.txt\")\n    return Verdict.Pass",
        ),
        "ctx.read_file takes a path relative to the project root, without `..`: `../x.txt`",
    );
}
