use crate::helpers::run_behaviors::*;
use std::time::Duration;

#[test]
fn own_work_grows_linearly() {
    // Compared on the same machine, so how fast it is doesn't matter: 4 times the oughts take
    // about 4 times as long when the work grows linearly, 16 times when it grows with the square.
    let small = many_oughts(250);
    let large = many_oughts(1000);
    for args in [&["lock"][..], &["run", "--skip-cue"][..], &["status"][..]] {
        let few = timed(small.path(), args, 0);
        let many = timed(large.path(), args, 0);
        assert!(
            many < few * 8 + Duration::from_secs(5),
            "{args:?} took {few:?} for 250 oughts and {many:?} for 1000"
        );
    }
}
