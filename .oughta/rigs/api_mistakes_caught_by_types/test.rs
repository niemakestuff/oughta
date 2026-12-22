use crate::common;
use crate::helpers::rig::*;
use common::{drift_of, lock, status_text, unlocked, write};
use serde_json::Value;

/// Shared fixtures whose values are the members of a fixture's context, and of the error of a
/// fixture that fails.
const FIXTURES: &str = "def list_members(ctx: SharedFixtureContext) -> list[str]:\n    return dir(ctx)\n\n\
def break_down(ctx: SharedFixtureContext) -> str:\n    fail(\"on purpose\")\n\n\
MEMBERS = SharedFixture(list_members, timeout_in_ms = 30000)\n\
FAILING = SharedFixture(break_down, timeout_in_ms = 30000)\n";

/// A probe that returns, as JSON, the members each value of the rig API has in a reading, after
/// the first reading (so that there's a previous reading). Each key is an expression for the
/// value in `rig_using`.
const LIST_MEMBERS: &str = "    ok = ctx.run_command([\"git\", \"--version\"])\n    missing = ctx.run_command([\"no-such-command-oughta\"])\n    last = ctx.previous_reading\n    found = {\n        \"ctx\": dir(ctx),\n        \"ctx.current_time\": dir(ctx.current_time),\n        \"ctx.run_command([\\\"git\\\"])\": dir(ok) + dir(missing),\n        \"ctx.run_command([\\\"git\\\"]).value\": dir(ok.value),\n        \"ctx.run_command([\\\"git\\\"]).error\": dir(missing.error),\n        \"Verdict.Fail(\\\"why\\\")\": dir(Verdict.Fail(\"why\")),\n        \"previous\": dir(last) if last != None else [],\n        \"fixture\": ctx.use_shared_fixture(MEMBERS).value,\n        \"fixture_error\": dir(ctx.use_shared_fixture(FAILING).error),\n        \"Rig()\": dir(Rig()),\n    }\n    return Verdict.Fail(json.encode(found))";

/// A rig whose function `use` evaluates `expression`, where `previous` is a PreviousReading,
/// `ctx` a ProbeContext[str], `fixture` a SharedFixtureContext and `fixture_error` a
/// SharedFixtureError. Nothing calls `use`: the typechecker checks it all the same.
fn rig_using(expression: &str) -> String {
    format!(
        "def use(ctx: ProbeContext[str], previous: PreviousReading, fixture: SharedFixtureContext, fixture_error: SharedFixtureError) -> str:\n    return str({expression})\n\n\
def probe(ctx: ProbeContext[str]) -> Verdict:\n    return Verdict.Pass\n\n\
def main() -> Rig:\n    return Rig().probe(probe)\n"
    )
}

#[test]
fn api_mistakes_caught_by_types() {
    let dir = unlocked(
        "always",
        &format!(
            "load(\"shared:fixtures.star\", \"FAILING\", \"MEMBERS\")\n\n{}",
            probe_rig("", LIST_MEMBERS)
        ),
    );
    let p = dir.path();
    write(p, ".oughta/shared/fixtures.star", FIXTURES);
    let (code, out) = lock(p, &["x"]);
    assert_eq!(code, 0, "{out}");
    verdict(p, &[]);
    let (_, reason) = verdict(p, &[]);
    let found: serde_json::Map<String, Value> = serde_json::from_str(&reason).expect(&reason);
    // Each value's expression is fine as it is, so only the misuse makes the rig BROKEN.
    for source in found.keys() {
        let dir = unlocked("always", &rig_using(source));
        let p = dir.path();
        assert_eq!(drift_of(p, "x"), "MISSING", "{source}\n{}", status_text(p));
    }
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
            // member is a method or a value, the typechecker refuses it. The Rig builder's
            // methods take any function, so only too many arguments is a type error there.
            let calls: &[&str] = if source == "Rig()" {
                &["({1: 2}, {1: 2}, {1: 2}, {1: 2})"]
            } else {
                &["({1: 2})", "({1: 2}, {1: 2}, {1: 2}, {1: 2})"]
            };
            for call in calls {
                assert_broken(
                    "always",
                    &rig_using(&format!("{source}.{member}{call}")),
                    "BROKEN",
                );
                checked += 1;
            }
        }
    }
    assert!(checked >= 70, "only {checked} misuses checked");
    // A member the function's context doesn't have: no store without a store type.
    assert_broken(
        "always",
        "def helper(ctx: Context) -> bool:\n    return ctx.read_store() == None\n\n\
def probe(ctx: ProbeContext[str]) -> Verdict:\n    return Verdict.Pass if helper(ctx) else Verdict.Fail(\"stored\")\n\n\
def main() -> Rig:\n    return Rig().probe(probe)\n",
        "read_store",
    );
    assert_broken(
        "always",
        "def probe(ctx: ProbeContext) -> Verdict:\n    ctx.write_store(\"x\")\n    return Verdict.Pass\n\n\
def main() -> Rig:\n    return Rig().probe(probe)\n",
        "write_store",
    );
}
