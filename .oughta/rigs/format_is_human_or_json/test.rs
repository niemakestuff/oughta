use crate::common;
use crate::helpers::run_behaviors::*;
use common::PASSING_RIG;

#[test]
fn format_is_human_or_json() {
    let dir = project(&spec(&[("x", "always")], ""), &[("x", PASSING_RIG)]);
    let p = dir.path();
    locked(p, &[]);
    for command in ["run", "drill", "status", "history"] {
        let o = go(p, &[command]);
        assert!(
            !o.stdout.starts_with('{') && !o.stdout.is_empty(),
            "{command} is human by default: {}",
            o.stdout
        );
        let (_, v) = json(p, &[command]);
        assert!(v.is_object(), "{command}");
        for format in ["xml", "JSON", "Human"] {
            assert_eq!(
                go(p, &[command, "--format", format]).code,
                2,
                "{command} --format {format}"
            );
        }
    }
}
