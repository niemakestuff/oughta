use super::unit_helpers::*;
use super::*;

#[test]
fn empty_command_could_not_start() {
    let dir = tempfile::tempdir().unwrap();
    let err = run_in(dir.path(), &[], None, 1000).unwrap_err();
    assert_eq!(
        err,
        CommandError {
            kind: CommandErrorKind::CouldNotStart,
            message: "run_command needs at least one argument: the command".into(),
        }
    );
}
