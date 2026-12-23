use crate::common;
use crate::helpers::rig::*;
use common::setup;

#[test]
fn main_builds_the_rig() {
    assert_broken("always", PASS_PROBE, "no main()");
    assert_broken(
        "always",
        &format!("{PASS_PROBE}\ndef main() -> int:\n    return 1\n"),
        "must return a Rig",
    );
    assert_broken(
        "always",
        &format!("{PASS_PROBE}\ndef main(n: int) -> Rig:\n    return Rig().probe(probe)\n"),
        "main()",
    );
    // A repeated method, named, with its location.
    let cue = "def cue(ctx: CueContext) -> bool:\n    return True\n\n";
    let case = "def case(param: int) -> Verdict:\n    return Verdict.Pass if param == 1 else Verdict.Fail(\"no\")\n\n";
    let cases = "cases = [(1, Verdict.Pass), (2, Verdict.Fail)]";
    for (checked, defs, chain, method, line) in [
        (
            "hourly",
            cue,
            ".cue(cue).cue(cue).probe(probe)".to_string(),
            "cue",
            8,
        ),
        (
            "always",
            "",
            ".probe(probe).probe(probe)".to_string(),
            "probe",
            5,
        ),
        (
            "always",
            case,
            format!(".probe(probe).drill_probe(case, {cases}).drill_probe(case, {cases})"),
            "drill_probe",
            8,
        ),
    ] {
        let rig = format!("{defs}{PASS_PROBE}\ndef main() -> Rig:\n    return Rig(){chain}\n");
        assert_broken(checked, &rig, &format!("Rig.{method} is called twice"));
        assert_broken(checked, &rig, &format!("rig.star:{line}"));
    }
    // A multi-line chain in parentheses is fine.
    let dir = setup(
        "always",
        &format!(
            "{PASS_PROBE}\ndef main() -> Rig:\n    return (\n        Rig()\n        .probe(probe)\n    )\n"
        ),
    );
    assert_eq!(verdict(dir.path(), &[]).0, "PASS");
}
