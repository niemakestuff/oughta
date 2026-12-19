use crate::common;
use crate::helpers::rig::*;
use common::setup;
use serde_json::Value;

/// A probe that returns, as JSON, the members each value of the rig API has in a reading, after
/// the first reading (so that there's a previous reading).
const LIST_MEMBERS: &str = "    ok = ctx.run_command([\"git\", \"--version\"])\n    missing = ctx.run_command([\"no-such-command-oughta\"])\n    last = ctx.previous_reading\n    found = {\n        \"ctx\": dir(ctx),\n        \"ctx.current_time\": dir(ctx.current_time),\n        \"ctx.run_command([\\\"git\\\"])\": dir(ok) + dir(missing),\n        \"ctx.run_command([\\\"git\\\"]).value\": dir(ok.value),\n        \"ctx.run_command([\\\"git\\\"]).error\": dir(missing.error),\n        \"Verdict.Fail(\\\"why\\\")\": dir(Verdict.Fail(\"why\")),\n        \"previous\": dir(last) if last != None else [],\n    }\n    return Verdict.Fail(json.encode(found))";

/// A rig whose probe evaluates `expression`, where `previous` is a PreviousReading and `ctx` a
/// ProbeContext[str].
fn rig_using(expression: &str) -> String {
    format!(
        "def use(ctx: ProbeContext[str], previous: PreviousReading) -> str:\n    return str({expression})\n\n\
def probe(ctx: ProbeContext[str]) -> Verdict:\n    last = ctx.previous_reading\n    if last != None:\n        return Verdict.Fail(use(ctx, last))\n    return Verdict.Pass\n\n\
def main() -> Rig:\n    return Rig().set_probe(probe)\n"
    )
}

#[test]
fn api_mistakes_caught_by_types() {
    let dir = setup("always", &probe_rig("", LIST_MEMBERS));
    verdict(dir.path(), &[]);
    let (_, reason) = verdict(dir.path(), &[]);
    let found: serde_json::Map<String, Value> = serde_json::from_str(&reason).expect(&reason);
    let mut checked = 0;
    for (source, members) in &found {
        let members: Vec<&str> = members
            .as_array()
            .unwrap()
            .iter()
            .map(|m| m.as_str().unwrap())
            .collect();
        assert!(!members.is_empty(), "{source} has no members");
        // A member that doesn't exist.
        assert_broken(
            "always",
            &rig_using(&format!("{source}.no_such_member")),
            "no_such_member",
        );
        for member in members {
            // Called with an argument of a type no member takes, and with too many: whether the
            // member is a method or a value, the typechecker refuses it.
            for call in ["({1: 2})", "({1: 2}, {1: 2}, {1: 2}, {1: 2})"] {
                assert_broken(
                    "always",
                    &rig_using(&format!("{source}.{member}{call}")),
                    "BROKEN",
                );
                checked += 1;
            }
        }
    }
    assert!(checked >= 50, "only {checked} misuses checked");
    // A member the function's context doesn't have: no store without a store type.
    assert_broken(
        "always",
        "def helper(ctx: Context) -> bool:\n    return ctx.read_store() == None\n\n\
def probe(ctx: ProbeContext[str]) -> Verdict:\n    return Verdict.Pass if helper(ctx) else Verdict.Fail(\"stored\")\n\n\
def main() -> Rig:\n    return Rig().set_probe(probe)\n",
        "read_store",
    );
    assert_broken(
        "always",
        "def probe(ctx: ProbeContext) -> Verdict:\n    ctx.write_store(\"x\")\n    return Verdict.Pass\n\n\
def main() -> Rig:\n    return Rig().set_probe(probe)\n",
        "write_store",
    );
}
