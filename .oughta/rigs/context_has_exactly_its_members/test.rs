use crate::common;
use crate::helpers::rig::*;
use common::setup;

#[test]
fn context_has_exactly_its_members() {
    let body =
        "    return Verdict.Fail(\"%s %s\" % (ctx.ought_name, \",\".join(sorted(dir(ctx)))))";
    let dir = setup("always", &probe_rig("", body));
    let (_, reason) = verdict(dir.path(), &[]);
    assert_eq!(
        reason,
        "x create_context_for_rig,current_time,ought_name,previous_reading,read_file,read_store,run_command,run_command_as_verdict,write_store"
    );
}
