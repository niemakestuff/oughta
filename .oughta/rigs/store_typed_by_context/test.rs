use crate::common;
use crate::helpers::rig::*;
use common::setup;

#[test]
fn store_is_typed_by_context() {
    let uses = |ctx: &str, line: &str| {
        format!(
            "Store = record(a = str, n = int)\n\ndef probe(ctx: {ctx}) -> Verdict:\n    {line}\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().set_probe(probe)\n"
        )
    };
    // No store type, no store methods; a wrong value or field is rejected before running.
    assert_broken(
        "always",
        &uses("ProbeContext", "ctx.read_store()"),
        "read_store",
    );
    assert_broken(
        "always",
        &uses("ProbeContext[str]", "ctx.write_store(1)"),
        "BROKEN",
    );
    assert_broken(
        "always",
        &uses(
            "ProbeContext[Store]",
            "s = ctx.read_store()\n    if s != None:\n        print(s.missing)",
        ),
        "missing",
    );
    // All store users of one rig agree on the type.
    assert_broken(
        "hourly",
        "def cue(ctx: CueContext[int]) -> bool:\n    return True\n\ndef probe(ctx: ProbeContext[str]) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().set_cue(cue).set_probe(probe)\n",
        "different store types",
    );
    // A record and a nested JSON type round-trip whole between readings.
    for (ty, first, value) in [
        ("Store", "Store(a = \"x\", n = 1)", "a=\"x\", n=1"),
        ("dict[str, list[int]]", "{\"k\": [1, 2]}", "{\"k\": [1, 2]}"),
        ("bool", "True", "True"),
    ] {
        let rig = format!(
            "Store = record(a = str, n = int)\n\ndef probe(ctx: ProbeContext[{ty}]) -> Verdict:\n    s = ctx.read_store()\n    ctx.write_store({first})\n    return Verdict.Fail(\"got %s\" % repr(s))\n\ndef main() -> Rig:\n    return Rig().set_probe(probe)\n"
        );
        let dir = setup("always", &rig);
        let p = dir.path();
        assert_eq!(verdict(p, &[]).1, "got None", "{ty}");
        let (_, reason) = verdict(p, &[]);
        assert!(reason.contains(value), "{ty}: {reason}");
    }
}
