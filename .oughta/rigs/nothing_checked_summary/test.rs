use crate::common;
use crate::helpers::run_behaviors::*;

#[test]
fn nothing_checked_summary() {
    let dir = common::project();
    for command in ["run", "drill"] {
        let o = go(dir.path(), &[command]);
        assert_eq!((o.code, o.stdout.as_str()), (0, "nothing checked\n"));
    }
    let dir = project(
        "intent: t\ng:\n  intent: G.\n  w:\n    intent: W.\n    checked: always\n    wip: true\n",
        &[],
    );
    for command in ["run", "drill"] {
        let o = go(dir.path(), &[command, "g"]);
        assert_eq!(
            (o.code, o.stdout.as_str()),
            (1, "nothing checked: all targets are WIP\n"),
            "{command}"
        );
        let o = go(dir.path(), &[command, "w"]);
        assert_eq!(o.code, 1);
        assert!(
            o.stdout
                .ends_with("- WIP      w\n\nnothing checked: all targets are WIP\n"),
            "{}",
            o.stdout
        );
    }
}
