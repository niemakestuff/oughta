use crate::common;
use crate::helpers::rig_runtime::*;
use common::setup;

#[test]
fn store_nesting_limited_to_100_levels() {
    // Lists, tuples, dicts and records each count as a level.
    let rig = |depth: usize| {
        format!(
            "Box = record(inner = typing.Any)\n\n# Typed Any, so the typechecker's type for x doesn't grow with each wrapping.\ndef wrap(x: typing.Any, i: int) -> typing.Any:\n    if i % 4 == 0:\n        return [x]\n    elif i % 4 == 1:\n        return {{\"k\": x}}\n    elif i % 4 == 2:\n        return Box(inner = x)\n    return (x,)\n\ndef nest(n: int) -> typing.Any:\n    x = []\n    for i in range(n):\n        x = wrap(x, i)\n    return x\n\ndef probe(ctx: ProbeContext[typing.Any]) -> Verdict:\n    s = ctx.read_store()\n    ctx.write_store(nest({}))\n    return Verdict.Fail(\"same %s\" % (s == nest({})))\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n",
            depth - 1,
            depth - 1
        )
    };
    // 100 levels are kept, with lists for the tuples, which the store refuses; tuples count
    // toward the limit below.
    let dir = setup("always", &rig(100).replace("(x,)", "[x]"));
    let p = dir.path();
    assert_eq!(verdict(p, &[]).1, "same False");
    assert_eq!(verdict(p, &[]).1, "same True");
    // More is ERROR, never a crash, even for a list holding itself.
    let why = "ctx.write_store: the value nests more than 100 levels deep (lists, tuples, dicts and records); the store keeps at most 100";
    assert_error(&rig(101), why);
    assert_error(&rig(10_000), why);
    assert_error(
        &probe_rig(
            "[typing.Any]",
            "    x = []\n    x.append(x)\n    ctx.write_store(x)\n    return Verdict.Pass",
        ),
        why,
    );
    // Also when the value isn't of the store's type: the nesting is checked first, so a value
    // too deep to print is never printed.
    assert_error(
        &probe_rig(
            "[int]",
            "    x = []\n    for i in range(200000):\n        x = [x]\n    ctx.write_store(any_of(x))\n    return Verdict.Pass",
        ),
        why,
    );
}
