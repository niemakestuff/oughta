use crate::common;
use crate::helpers::rig::*;
use common::setup;

/// A rig for `when: VALUE` whose cue and probe take `ctx` typed `cue_ctx` and `probe_ctx`.
fn rig(cue_ctx: &str, probe_ctx: &str) -> String {
    format!(
        "def cue(ctx: {cue_ctx}) -> bool:\n    return True\n\n\
def probe(ctx: {probe_ctx}) -> Verdict:\n    return Verdict.Pass\n\n\
def main() -> Rig:\n    return Rig().set_cue(cue).set_probe(probe)\n"
    )
}

#[test]
fn contexts_per_role() {
    // Each role gets its own context; a helper typed Context[T] accepts either, and the store it
    // reads and writes is the rig's.
    let ok = "Store = record(count = int)\n\n\
def bump(ctx: Context[Store]) -> int:\n    s = ctx.read_store()\n    n = 1 if s == None else s.count + 1\n    ctx.write_store(Store(count = n))\n    return n\n\n\
def named(ctx: Context) -> str:\n    return ctx.ought_name\n\n\
def cue(ctx: CueContext[Store]) -> bool:\n    return bump(ctx) > 0 and named(ctx) == \"x\"\n\n\
def probe(ctx: ProbeContext[Store]) -> Verdict:\n    return Verdict.Fail(\"%s %d\" % (named(ctx), bump(ctx)))\n\n\
def case(ctx: ProbeContext, param: int) -> Verdict:\n    return Verdict.Pass if param > 0 else Verdict.Fail(named(ctx))\n\n\
def main() -> Rig:\n    return Rig().set_cue(cue).set_probe(probe).set_drill_probe(case, cases = [(1, Verdict.Pass), (0, Verdict.Fail)])\n";
    let dir = setup("daily", ok);
    assert_eq!(verdict(dir.path(), &[]), ("FAIL".into(), "x 2".into()));
    assert_eq!(verdict(dir.path(), &[]), ("FAIL".into(), "x 4".into()));

    // The wrong role's context, or a helper's, is BROKEN, saying the type to use.
    for (cue_ctx, probe_ctx, why) in [
        (
            "ProbeContext",
            "ProbeContext",
            "parameter `ctx` of the cue `cue` must be typed CueContext, not ProbeContext",
        ),
        (
            "CueContext[str]",
            "CueContext[str]",
            "parameter `ctx` of the probe `probe` must be typed ProbeContext[str], not CueContext[str]",
        ),
        (
            "Context[str]",
            "ProbeContext[str]",
            "parameter `ctx` of the cue `cue` must be typed CueContext[str], not Context[str]",
        ),
        (
            "CueContext",
            "Context",
            "parameter `ctx` of the probe `probe` must be typed ProbeContext, not Context",
        ),
        (
            "CueContext",
            "int",
            "parameter `ctx` of the probe `probe` must be typed ProbeContext or ProbeContext[T], not int",
        ),
    ] {
        assert_broken("daily", &rig(cue_ctx, probe_ctx), why);
    }
    assert_broken(
        "always",
        "def probe(ctx: ProbeContext) -> Verdict:\n    return Verdict.Pass\n\n\
def case(ctx: CueContext, param: int) -> Verdict:\n    return Verdict.Pass\n\n\
def main() -> Rig:\n    return Rig().set_probe(probe).set_drill_probe(case, cases = [(1, Verdict.Pass), (0, Verdict.Fail)])\n",
        "parameter `ctx` of the drill probe `case` must be typed ProbeContext, not CueContext",
    );

    // A helper typed Context sees only the members every context has: no store.
    assert_broken(
        "always",
        "def helper(ctx: Context) -> bool:\n    return ctx.read_store() == None\n\n\
def probe(ctx: ProbeContext[str]) -> Verdict:\n    return Verdict.Pass if helper(ctx) else Verdict.Fail(\"stored\")\n\n\
def main() -> Rig:\n    return Rig().set_probe(probe)\n",
        "read_store",
    );
}
