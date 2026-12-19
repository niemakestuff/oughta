use crate::common;
use crate::helpers::rig_runtime::*;
use common::setup;

#[test]
fn store_ints_of_any_size_read_back() {
    for value in [
        "1180591620717411303424",
        "-1180591620717411303424",
        "18446744073709551615",
        "-9223372036854775808",
    ] {
        let body = format!(
            "    s = ctx.read_store()\n    ctx.write_store({value})\n    return Verdict.Fail(\"got %s\" % repr(s))"
        );
        let dir = setup("always", &probe_rig("[int]", &body));
        let p = dir.path();
        assert_eq!(verdict(p, &[]).1, "got None", "{value}");
        assert_eq!(verdict(p, &[]).1, format!("got {value}"), "{value}");
    }
}
