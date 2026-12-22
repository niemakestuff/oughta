use crate::helpers::agents::*;

#[test]
fn shared_function_builds_a_whole_rig() {
    for topic in ["rig", "contract"] {
        let text = help(topic);
        let line = text
            .lines()
            .find(|l| l.contains("build a whole `Rig`"))
            .unwrap_or_else(|| {
                panic!(
                    "`oughta help {topic}` doesn't say a shared function can build a whole `Rig`"
                )
            });
        assert_teaches(
            topic,
            line,
            &[
                "`.oughta/shared/`",
                "closing over its parameters",
                "differ only in a path or a number",
                "`main()` is one call",
            ],
        );
    }
}
