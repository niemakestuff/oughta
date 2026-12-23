use crate::helpers::rig_runtime::*;

#[test]
fn store_write_checked_at_runtime() {
    let rig = |store: &str, value: &str| {
        format!(
            "{ANY_OF}def helper() -> int:\n    return 1\n\ndef probe(ctx: ProbeContext[{store}]) -> Verdict:\n    ctx.write_store(any_of({value}))\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n"
        )
    };
    assert_error(
        &rig("int", "\"seven\""),
        "ctx.write_store takes the store's type int, not `\"seven\"`",
    );
    assert_error(
        &rig("typing.Any", "helper"),
        "the store must be JSON-compatible: Operation `serde::serialize` not supported on type `function`",
    );
}
