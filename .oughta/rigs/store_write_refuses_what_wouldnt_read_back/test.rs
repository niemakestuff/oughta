use crate::common;
use crate::helpers::rig_runtime::*;
use common::setup;

#[test]
fn store_write_refuses_what_wouldnt_read_back() {
    let rig = |store: &str, value: &str| {
        format!(
            "def probe(ctx: ProbeContext[{store}]) -> Verdict:\n    ctx.write_store({value})\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().set_probe(probe)\n"
        )
    };
    // JSON keys are strings and JSON has no tuples: these would read back as None or changed.
    for (store, value) in [
        ("dict[int, str]", "{1: \"a\"}"),
        ("list[dict[int, str]]", "[{1: \"a\"}]"),
        ("typing.Any", "{1: \"a\"}"),
        ("typing.Any", "(1, 2)"),
    ] {
        assert_error(&rig(store, value), "the store must be JSON-compatible: ");
    }
    // What would read back as another record, as read_store would give it, is refused too.
    let records = "Pair = record(a = int)
Twin = record(a = int)

";
    for (store, value, shown, back) in [
        (
            "typing.Any",
            "{\"a\": 1}",
            "{\"a\": 1}",
            "record[Pair](a=1)",
        ),
        (
            "Pair | Twin",
            "Twin(a = 1)",
            "record[Twin](a=1)",
            "record[Pair](a=1)",
        ),
    ] {
        assert_error(
            &format!("{records}{}", rig(store, value)),
            &format!("the store must be JSON-compatible: `{shown}` would read back as `{back}`"),
        );
    }
    // JSON has no NaN or infinity: they would read back as None.
    for value in ["float(\"nan\")", "float(\"inf\")", "-float(\"inf\")"] {
        assert_error(&rig("float", value), "the store must be JSON-compatible: ");
    }
    // What JSON keeps is written, floats and None included.
    let dir = setup("always", &rig("dict[str, list[int]]", "{\"a\": [1, 2]}"));
    assert_eq!(verdict(dir.path(), &[]).0, "PASS");
    let dir = setup("always", &rig("list[float | None]", "[1.5, None]"));
    assert_eq!(verdict(dir.path(), &[]).0, "PASS");
    // However many records it holds, even with another record type to rule out for each.
    let many = "F = record(path = str, size = int)\nG = record(path = str)\n\ndef probe(ctx: ProbeContext[list[F]]) -> Verdict:\n    s = ctx.read_store()\n    ctx.write_store([F(path = \"f%d\" % i, size = i) for i in range(30000)])\n    if s == None:\n        return Verdict.Fail(\"nothing stored\")\n    return Verdict.Fail(\"read %d %s\" % (len(s), s[-1]))\n\ndef main() -> Rig:\n    return Rig().set_probe(probe)\n";
    let dir = setup("always", many);
    let p = dir.path();
    assert_eq!(verdict(p, &[]).1, "nothing stored");
    assert_eq!(
        verdict(p, &[]).1,
        "read 30000 record[F](path=\"f29999\", size=29999)"
    );
}
