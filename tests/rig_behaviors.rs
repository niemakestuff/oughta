//! The rig contract in detail: rig function shapes, the builder, loading, Context members,
//! verdict values, drill cases and the rig examples in the docs. One test per `rig_*` ought
//! under `oughts/tool/rigs/`.

#[path = "../.oughta/shared/rust/common.rs"]
mod common;
#[path = "../.oughta/shared/rust/helpers/rig_behaviors.rs"]
mod helpers;

use helpers::*;

use common::setup;

// ---- rig functions ----

// ---- the builder ----

// ---- loading ----

// ---- Context ----

#[test]
fn arguments_reach_the_program_as_given() {
    // git prints its arguments back, quoted for sh: no shell expanded, split or joined them.
    let body = "    out = ctx.run_command([\"git\", \"rev-parse\", \"--sq-quote\", \"a b\", \"*\", \"$HOME\", \"|\", \"\\\"q\\\"\", \"%PATH%\", \"it's\", \"\", \"x\\\\\"])\n    return Verdict.Fail(out.value.standard_output.strip())";
    let dir = setup("always", &probe_rig("", body));
    assert_eq!(
        verdict(dir.path(), &[]),
        (
            "FAIL".into(),
            r#"'a b' '*' '$HOME' '|' '"q"' '%PATH%' 'it'\''s' '' 'x\'"#.into()
        )
    );
}

// ---- verdict values ----

// ---- drill cases ----

// ---- the docs ----
