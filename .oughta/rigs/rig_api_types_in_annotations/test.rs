use crate::common;
use crate::helpers::rig_behaviors::*;
use common::setup;

#[test]
fn rig_api_types_in_annotations() {
    let rig = "def describe(t: Time, last: PreviousReading | None, r: Result, o: CommandOutput, e: CommandError, k: VerdictKind) -> str:\n    return \"%s %s %s %d %s %s\" % (t.date_iso != \"\", last == None, r.is_ok, o.exit_code, e.kind, k == Verdict.Pass)\n\n\
def typed_only(f: SharedFixture, e: SharedFixtureError, c: SharedFixtureContext) -> None:\n    pass\n\n\
def probe(ctx: ProbeContext) -> Verdict:\n    ok = ctx.run_command([\"git\", \"--version\"])\n    missing = ctx.run_command([\"no-such-command-oughta\"])\n    return Verdict.Fail(describe(ctx.current_time, ctx.previous_reading, ok, ok.value, missing.error, Verdict.Pass))\n\n\
def main() -> Rig:\n    return Rig().probe(probe)\n";
    let dir = setup("always", rig);
    assert_eq!(
        verdict(dir.path(), &[]),
        ("FAIL".into(), "True True True 0 NotFound True".into())
    );
}
