use crate::common::{read, write};
use crate::helpers::run_behaviors::*;
use std::path::Path;
use std::time::Duration;

/// A trivial rig with every part: a cue that fires, a probe that passes and two drill cases.
const CUED_RIG: &str = "def cue(ctx: CueContext) -> bool:\n    return True\n\ndef probe(ctx: ProbeContext) -> Verdict:\n    return Verdict.Pass\n\ndef case(ctx: ProbeContext, param: int) -> Verdict:\n    if param == 1:\n        return Verdict.Pass\n    return Verdict.Fail(\"not 1\")\n\ndef main() -> Rig:\n    return Rig().cue(cue).probe(probe).drill_probe(case, cases = [(1, Verdict.Pass), (2, Verdict.Fail)])\n";

/// `many_oughts(n)`, each ought checked by a cue, with `CUED_RIG`.
fn many_cued_oughts(n: usize) -> tempfile::TempDir {
    let dir = many_oughts(n);
    let p: &Path = dir.path();
    for f in 0..n.div_ceil(100) {
        let file = format!("oughts/g{f:02}.yaml");
        let spec = read(p, &file).replace("checked: always", "checked: on every run");
        write(p, &file, &spec);
    }
    for i in 0..n {
        write(p, &format!(".oughta/rigs/o{i:04}/rig.star"), CUED_RIG);
    }
    dir
}

#[test]
fn own_work_grows_linearly() {
    // Compared on the same machine, so how fast it is doesn't matter: 4 times the oughts take
    // about 4 times as long when the work grows linearly, 16 times when it grows with the square.
    let small = many_cued_oughts(250);
    let large = many_cued_oughts(1000);
    for args in [
        &["lock"][..],
        &["run"][..],
        &["run", "--skip-cue"][..],
        &["drill"][..],
        &["status"][..],
    ] {
        let few = timed(small.path(), args, 0);
        let many = timed(large.path(), args, 0);
        assert!(
            many < few * 8 + Duration::from_secs(5),
            "{args:?} took {few:?} for 250 oughts and {many:?} for 1000"
        );
    }
}
