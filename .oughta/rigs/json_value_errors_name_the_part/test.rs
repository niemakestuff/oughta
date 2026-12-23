use crate::helpers::rig_runtime::*;
use crate::helpers::shared_fixtures::*;

const RECORDS: &str = "Pair = record(a = int)\nTwin = record(a = int)\n\n";

fn store_rig(store: &str, value: &str) -> String {
    format!(
        "{RECORDS}def probe(ctx: ProbeContext[{store}]) -> Verdict:\n    ctx.write_store({value})\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n"
    )
}

#[test]
fn json_value_errors_name_the_part() {
    const KEEPS: &str = "; the store keeps only what JSON holds: records, str, int, float, bool, None, lists and dicts with str keys";
    for (store, value, part) in [
        (
            "typing.Any",
            "{\"pair\": (1, 2)}",
            "a tuple at `[\"pair\"]` would read back as a list",
        ),
        (
            "typing.Any",
            "(1, 2)",
            "a tuple at the top level would read back as a list",
        ),
        (
            "typing.Any",
            "[1, {\"x\": [float(\"nan\")]}]",
            "a float at `[1][\"x\"][0]` would read back as None",
        ),
        (
            "Pair | Twin",
            "Twin(a = 1)",
            "a record[Twin] at the top level would read back as a record[Pair]",
        ),
        (
            "typing.Any",
            "{\"a\": 1}",
            "a dict at the top level would read back as a record[Pair]",
        ),
        // The first part that wouldn't, in order.
        (
            "typing.Any",
            "{\"a\": (1,), \"b\": (2,)}",
            "a tuple at `[\"a\"]` would read back as a list",
        ),
    ] {
        // Exactly this, so never the whole value.
        let dir = crate::common::setup("always", &store_rig(store, value));
        assert_eq!(
            verdict(dir.path(), &[]),
            (
                "ERROR".to_string(),
                format!(
                    ".oughta/rigs/x/rig.star:5: the store must be JSON-compatible: {part}{KEEPS}"
                )
            ),
            "{value}"
        );
    }
    // A shared fixture's value.
    let star = "def create_pair(ctx: SharedFixtureContext) -> dict[str, typing.Any]:\n    return {\"pair\": [0, (1, 2)]}\n\nNOT_JSON = SharedFixture(create_pair, timeout_in_ms = 30000)\n";
    let rig = fixture_rig("errors.star", "NOT_JSON", "Verdict.Pass", 30000);
    let dir = fixture_project(&[("x", &rig)], &[(".oughta/shared/errors.star", star)]);
    let (_, found) = readings(dir.path(), &[]);
    assert_eq!(
        found["x"],
        (
            "UNKNOWN".to_string(),
            "Failed: a shared fixture's value must be JSON: str, int, float, bool, None, lists and dicts with str keys; a tuple at `[\"pair\"][1]` would read back as a list".to_string()
        )
    );
}
