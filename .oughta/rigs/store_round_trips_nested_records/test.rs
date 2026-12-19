use crate::common;
use crate::helpers::rig::*;
use common::setup;

#[test]
fn store_round_trips_nested_records() {
    // Records inside a record, a list and a dict, next to a dict with a record's field names.
    let types = "Inner = record(n = int)\nOuter = record(inner = Inner, items = list[Inner], by = dict[str, Inner], plain = dict[str, int])\n\n";
    for (ty, first, value) in [
        (
            "Outer",
            "Outer(inner = Inner(n = 1), items = [Inner(n = 2)], by = {\"k\": Inner(n = 3)}, plain = {\"n\": 4})",
            "record[Outer](inner=record[Inner](n=1), items=[record[Inner](n=2)], by={\"k\": record[Inner](n=3)}, plain={\"n\": 4})",
        ),
        ("list[Inner]", "[Inner(n = 5)]", "[record[Inner](n=5)]"),
        ("dict[str, int]", "{\"n\": 6}", "{\"n\": 6}"),
    ] {
        let rig = format!(
            "{types}def probe(ctx: ProbeContext[{ty}]) -> Verdict:\n    s = ctx.read_store()\n    ctx.write_store({first})\n    return Verdict.Fail(\"got %s\" % repr(s))\n\ndef main() -> Rig:\n    return Rig().set_probe(probe)\n"
        );
        let dir = setup("always", &rig);
        let p = dir.path();
        assert_eq!(verdict(p, &[]).1, "got None", "{ty}");
        assert_eq!(verdict(p, &[]).1, format!("got {value}"), "{ty}");
    }

    // Record types with the same field names: JSON can't tell them apart, but the type of the
    // field holding them can, however many fields and records there are.
    let fields: Vec<String> = (0..12)
        .map(|n| format!("f{n} = {}", if n % 2 == 0 { "A" } else { "B" }))
        .collect();
    let values: Vec<String> = (0..12)
        .map(|n| format!("f{n} = {}(v = [])", if n % 2 == 0 { "A" } else { "B" }))
        .collect();
    let types = format!(
        "A = record(v = list[int])\nB = record(v = list[str])\nMany = record({})\nWrap = record(b = B)\n\n",
        fields.join(", ")
    );
    let rig = format!(
        "{types}def probe(ctx: ProbeContext[list[Many | Wrap]]) -> Verdict:\n    s = ctx.read_store()\n    if s == None:\n        ctx.write_store([Many({})] * 20)\n    elif len(s) == 20:\n        ctx.write_store([Wrap(b = B(v = []))] * 11000)\n    return Verdict.Fail(\"got %s\" % repr(s and (len(s), s[0])))\n\ndef main() -> Rig:\n    return Rig().set_probe(probe)\n",
        values.join(", ")
    );
    let dir = setup("always", &rig);
    let p = dir.path();
    assert_eq!(verdict(p, &[]), ("FAIL".into(), "got None".into()));
    let many: Vec<String> = (0..12)
        .map(|n| format!("f{n}=record[{}](v=[])", if n % 2 == 0 { "A" } else { "B" }))
        .collect();
    assert_eq!(
        verdict(p, &[]),
        (
            "FAIL".into(),
            format!("got (20, record[Many]({}))", many.join(", "))
        )
    );
    assert_eq!(
        verdict(p, &[]),
        (
            "FAIL".into(),
            "got (11000, record[Wrap](b=record[B](v=[])))".into()
        )
    );
}
