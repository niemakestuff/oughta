use crate::common;
use crate::helpers::rig::*;
use common::setup;

const CUE_MEMBERS: &str = "create_context_for_rig,current_time,ought_name,previous_reading,read_file,read_store,run_command,run_command_as_verdict,write_store";

#[test]
fn context_has_exactly_its_members() {
    let body =
        "    return Verdict.Fail(\"%s %s\" % (ctx.ought_name, \",\".join(sorted(dir(ctx)))))";
    let dir = setup("always", &probe_rig("", body));
    let (_, reason) = verdict(dir.path(), &[]);
    assert_eq!(
        reason,
        "x create_context_for_rig,current_time,ought_name,previous_reading,read_file,read_store,run_command,run_command_as_verdict,use_shared_fixture,write_store"
    );
    // A cue's context has the same members but use_shared_fixture: the probe runs only if so.
    let rig = format!(
        "def cue(ctx: CueContext) -> bool:
    return \",\".join(sorted(dir(ctx))) == \"{CUE_MEMBERS}\"

def probe(ctx: ProbeContext) -> Verdict:
    return Verdict.Fail(\"cue saw its members\")

def main() -> Rig:
    return Rig().cue(cue).probe(probe)
"
    );
    let dir = setup("daily", &rig);
    assert_eq!(
        verdict(dir.path(), &[]),
        ("FAIL".into(), "cue saw its members".into())
    );
}
